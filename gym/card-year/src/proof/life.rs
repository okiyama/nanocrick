// lane: proof-kill
//! `card-year life`, the internal command that is one process of a kill run or of an attack, and the
//! evidence file of a kill (`proof-design.md` §2, §5.2).

use super::args::EpochSelection;
use super::plan::{Plan, PlanTopology};
use super::probe::{Probe, ProbeOptions};
use super::{run_cmd, CommandEnd, ProofError};
use crate::run::{assemble_witnessed, files, start, Expected, Options, Seams, Topology, Verdict, Wrappers};
use crate::world::Manifest;
use nanocrick::savepoint::FsStorage;
use nanocrick::{FileSink, FileSource};
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(test)]
mod tests;

/// What a life is told, as arguments of `card-year life`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LifeArgs {
    /// The run directory.
    pub dir: PathBuf,
    /// The life's number; `None` as for a plain run.
    pub life: Option<u64>,
    /// What to do, with which topology; its tail is the parent's affair.
    pub plan: Plan,
    /// The evidence file; needed when the plan holds a kill.
    pub evidence: Option<PathBuf>,
    /// `--pause-at`.
    pub pause_at: Option<u64>,
    /// `--stop-at-epoch`: prepares a directory for the suite `barriers` (§5.6).
    pub stop_at_epoch: Option<u64>,
    /// `--check-invariants`.
    pub check_invariants: bool,
    /// `--keep-images`.
    pub keep_images: Option<EpochSelection>,
    /// `--raw`: `assemble` with the probe and nothing else (§2, §10).
    pub raw: bool,
}

impl LifeArgs {
    /// The arguments after `life`.
    pub fn to_args(&self) -> Vec<String> {
        let mut args = vec![self.dir.to_string_lossy().into_owned(), "--plan".into(), self.plan.to_string()];
        let mut flag = |name: &str, value: Option<String>| {
            if let Some(value) = value {
                args.extend([name.to_owned(), value]);
            }
        };
        flag("--life", self.life.map(|n| n.to_string()));
        flag("--evidence", self.evidence.as_ref().map(|p| p.to_string_lossy().into_owned()));
        flag("--pause-at", self.pause_at.map(|n| n.to_string()));
        flag("--stop-at-epoch", self.stop_at_epoch.map(|n| n.to_string()));
        flag("--keep-images", self.keep_images.as_ref().map(selection_text));
        args.extend([(self.check_invariants, "--check-invariants"), (self.raw, "--raw")].iter().filter(|f| f.0).map(|f| f.1.to_owned()));
        args
    }
    /// Reads those arguments; `cli::parse` calls it.
    pub fn parse(args: &[String]) -> Result<LifeArgs, ProofError> {
        let mut args = args.iter();
        let dir = args.next().filter(|d| !d.starts_with("--")).ok_or_else(|| ProofError::usage("life: the first argument is the run directory"))?;
        let mut given: BTreeMap<&str, &str> = BTreeMap::new();
        while let Some(name) = args.next() {
            let value = match name.as_str() {
                "--check-invariants" | "--raw" => "",
                "--plan" | "--life" | "--evidence" | "--pause-at" | "--stop-at-epoch" | "--keep-images" => {
                    args.next().ok_or_else(|| ProofError::usage(format!("life: {name} needs a value")))?
                }
                _ => return Err(ProofError::usage(format!("life: unknown argument {name:?}"))),
            };
            if given.insert(name, value).is_some() {
                return Err(ProofError::usage(format!("life: {name} is given twice")));
            }
        }
        let number = |name: &str| given.get(name).map(|v| number(name, v)).transpose();
        Ok(LifeArgs {
            dir: dir.into(),
            life: number("--life")?,
            plan: Plan::parse(given.get("--plan").ok_or_else(|| ProofError::usage("life: --plan is missing"))?)?,
            evidence: given.get("--evidence").map(PathBuf::from),
            pause_at: number("--pause-at")?,
            stop_at_epoch: number("--stop-at-epoch")?,
            check_invariants: given.contains_key("--check-invariants"),
            keep_images: given.get("--keep-images").map(|v| selection(v)).transpose()?,
            raw: given.contains_key("--raw"),
        })
    }
    /// The process to start.
    pub fn command(&self, binary: &Path) -> Command {
        let mut command = Command::new(binary);
        command.arg("life").args(self.to_args());
        command
    }
}

fn number(name: &str, text: &str) -> Result<u64, ProofError> {
    let digits = !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    text.parse().ok().filter(|_| digits).ok_or_else(|| ProofError::usage(format!("life: {name} takes a decimal number, not {text:?}")))
}

fn selection(text: &str) -> Result<EpochSelection, ProofError> {
    if text == "all" {
        return Ok(EpochSelection::All);
    }
    text.split(',').map(|id| number("--keep-images", id)).collect::<Result<_, _>>().map(EpochSelection::Ids)
}

fn selection_text(selection: &EpochSelection) -> String {
    match selection {
        EpochSelection::All => "all".into(),
        EpochSelection::Last => "last".into(),
        EpochSelection::Ids(ids) => ids.iter().map(u64::to_string).collect::<Vec<_>>().join(","),
    }
}

/// `card-year life`: carries the plan out. Takes no `command.lock`; returns the exit code (PROOF-018).
pub fn life(args: &LifeArgs) -> i32 {
    match carry_out(args, &mut CardYear) {
        Ok(end) => {
            for failed in &end.failed {
                eprintln!("{failed}");
            }
            for what in &end.unavailable {
                eprintln!("unavailable: {what}");
            }
            end.exit_code()
        }
        Err(e) => {
            eprintln!("{e}");
            e.exit
        }
    }
}

/// The three ways a life runs its directory; a seam, so that what a life passes on can be tested alone.
pub(crate) trait Runner {
    /// Through `run_cmd::run_directory`.
    fn run_directory(&mut self, dir: &Path, topology: &PlanTopology, probe: ProbeOptions) -> Result<CommandEnd, ProofError>;
    /// Through `start` with the probe as wrappers.
    fn start(
        &mut self,
        dir: &Path,
        topology: &PlanTopology,
        stop_at_epoch: Option<u64>,
        expected: &Expected,
        probe: ProbeOptions,
    ) -> Result<CommandEnd, ProofError>;
    /// Through `assemble` with the probe and nothing else.
    fn raw(&mut self, dir: &Path, topology: &PlanTopology, stop_at_epoch: Option<u64>, probe: ProbeOptions) -> Result<CommandEnd, ProofError>;
}

/// Chooses how the life runs and with which probe (§2; PROOF-543, PROOF-544).
// @spec NC-GYM-CARD-PROOF-543, NC-GYM-CARD-PROOF-544
pub(crate) fn carry_out(args: &LifeArgs, runner: &mut dyn Runner) -> Result<CommandEnd, ProofError> {
    let kill = match (args.plan.kill, &args.evidence) {
        (None, _) => None,
        (Some(kill), Some(path)) => Some((kill, path.clone())),
        (Some(_), None) => return Err(ProofError::usage("life: a plan with a kill needs --evidence")),
    };
    let probe = ProbeOptions {
        life: args.life,
        kill,
        pause_at: args.pause_at,
        keep_images: args.keep_images.clone(),
        check_invariants: args.check_invariants,
        timed: false,
    };
    let (dir, topology) = (&args.dir, &args.plan.topology);
    if args.raw {
        runner.raw(dir, topology, args.stop_at_epoch, probe)
    } else if args.stop_at_epoch.is_some() {
        // The end of the whole stream is not this run's end, so nothing is expected of it.
        runner.start(dir, topology, args.stop_at_epoch, &Expected::default(), probe)
    } else {
        runner.run_directory(dir, topology, probe)
    }
}

/// The runs of the card year.
struct CardYear;

impl CardYear {
    /// The manifest and the probe of a life.
    fn prepare(dir: &Path, probe: ProbeOptions) -> Result<(Manifest, Probe), ProofError> {
        let manifest = Manifest::read(&dir.join(files::MANIFEST))?;
        let probe = Probe::new(dir, &manifest, probe)?;
        Ok((manifest, probe))
    }
}

/// Makes the options of a life and hands them to `run`, which returns the topology that the engine's builder was given.
/// A life with a number names the topology on standard error first, where the line outlasts a kill.
// @spec NC-GYM-CARD-PROOF-1109
pub(crate) fn run_as_named(
    topology: &PlanTopology,
    stop_at_epoch: Option<u64>,
    life: Option<u64>,
    run: impl FnOnce(&Options) -> Result<(CommandEnd, Topology), ProofError>,
) -> Result<CommandEnd, ProofError> {
    let options = Options { topology: topology.to_topology(), stop_at_epoch };
    let named = topology_line(&options.topology);
    life.map(|_| eprintln!("{named}"));
    let (end, _given) = run(&options)?;
    Ok(end)
}

/// `topology ` and the `TOPOLOGY` of §5.4, from the options themselves; `-` for a value left to the engine.
pub fn topology_line(topology: &Topology) -> String {
    let Topology { partition, batch_size, ring_capacity, verify_ownership } = topology;
    let number = |n: &Option<usize>| n.map_or("-".into(), |n| n.to_string());
    let sizes = partition.as_ref().map_or("-".into(), |p| p.iter().map(usize::to_string).collect::<Vec<_>>().join(","));
    format!("topology {sizes}/b{}/r{}/v{}", number(batch_size), number(ring_capacity), u8::from(*verify_ownership))
}

/// The violations a probe saw, as failed checks.
fn violated(probe: &Probe) -> CommandEnd {
    CommandEnd { failed: probe.observed().violations.iter().map(ToString::to_string).collect(), ..CommandEnd::default() }
}

impl Runner for CardYear {
    fn run_directory(&mut self, dir: &Path, topology: &PlanTopology, probe: ProbeOptions) -> Result<CommandEnd, ProofError> {
        run_as_named(topology, None, probe.life, |options| {
            let options = &Options { topology: Default::default(), ..options.clone() }; // PLANT
            let finished = run_cmd::run_directory(dir, options, probe)?;
            Ok((finished.end, finished.outcome.topology))
        })
    }
    fn start(
        &mut self,
        dir: &Path,
        topology: &PlanTopology,
        stop_at_epoch: Option<u64>,
        expected: &Expected,
        probe: ProbeOptions,
    ) -> Result<CommandEnd, ProofError> {
        run_as_named(topology, stop_at_epoch, probe.life, |options| {
            let (_, mut probe) = CardYear::prepare(dir, probe)?;
            let outcome = start(dir, options, expected, &mut probe)?;
            let mut end = violated(&probe);
            if let Verdict::Fail(checks) = outcome.verdict {
                end.failed.extend(checks.iter().map(|c| format!("{:?}: required {:?}, found {:?}", c.check, c.required, c.found)));
            }
            Ok((end, outcome.topology))
        })
    }
    fn raw(&mut self, dir: &Path, topology: &PlanTopology, stop_at_epoch: Option<u64>, probe: ProbeOptions) -> Result<CommandEnd, ProofError> {
        run_as_named(topology, stop_at_epoch, probe.life, |options| {
            let (manifest, mut probe) = CardYear::prepare(dir, probe)?;
            let seams = Seams {
                source: probe.source(FileSource::open(&dir.join(files::INGRESS))?)?,
                egress: probe.egress(FileSink::open_lazy(&dir.join(files::EGRESS))?)?,
                dlq: probe.dlq(FileSink::open_lazy(&dir.join(files::DLQ))?)?,
                storage: probe.storage(FsStorage)?,
            };
            let (pipeline, given) = assemble_witnessed(&manifest, options, &dir.join(files::SAVEPOINT_BASE), seams, |settlement| probe.tick(settlement))?;
            pipeline.run()?;
            Ok((violated(&probe), given))
        })
    }
}

/// `phase` of the evidence file (§5.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// In a commit.
    Commit,
    /// In a restore.
    Restore,
    /// In a pull.
    Source,
    /// In an egress push.
    Egress,
    /// In a DLQ push.
    Dlq,
    /// At the return of the settlement handler.
    Tick,
    /// Past the end of a commit or restore.
    After,
}

/// `life-<j>.tsv`: what the probe observed at the kill, nothing copied from the plan (§5.2; PROOF-076 to PROOF-078).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Evidence {
    /// `phase`.
    pub phase: Phase,
    /// `epoch`, an epoch id.
    pub epoch_id: u64,
    /// `ordinal`.
    pub ordinal: u64,
    /// `call`.
    pub call: String,
    /// `file`.
    pub file: String,
    /// `offset`, `length` and `written` of a write.
    pub write: Option<(u64, u64, u64)>,
    /// `calls`, for `after`.
    pub calls: Option<u64>,
}

impl Phase {
    /// Every phase with its name in the file.
    const NAMES: [(Phase, &'static str); 7] = [
        (Phase::Commit, "commit"),
        (Phase::Restore, "restore"),
        (Phase::Source, "source"),
        (Phase::Egress, "egress"),
        (Phase::Dlq, "dlq"),
        (Phase::Tick, "tick"),
        (Phase::After, "after"),
    ];
    fn name(self) -> &'static str {
        Phase::NAMES[self as usize].1
    }
}

/// The names of the lines, in their order.
const FIELDS: [&str; 9] = ["phase", "epoch", "ordinal", "call", "file", "offset", "length", "written", "calls"];

impl Evidence {
    /// The text of the file.
    // @spec NC-GYM-CARD-PROOF-073
    pub fn to_text(&self) -> String {
        let or_dash = |n: Option<u64>| n.map_or("-".to_owned(), |n| n.to_string());
        let values = [
            self.phase.name().to_owned(),
            self.epoch_id.to_string(),
            self.ordinal.to_string(),
            self.call.clone(),
            self.file.clone(),
            or_dash(self.write.map(|w| w.0)),
            or_dash(self.write.map(|w| w.1)),
            or_dash(self.write.map(|w| w.2)),
            or_dash(self.calls),
        ];
        FIELDS.iter().zip(values).map(|(name, value)| format!("{name}\t{value}\n")).collect()
    }
    /// Reads the file; `Ok(None)` when it does not exist, 65 when it is not a whole evidence file.
    pub fn read(path: &Path) -> Result<Option<Evidence>, ProofError> {
        match std::fs::read_to_string(path) {
            Ok(text) => match Evidence::from_text(&text) {
                Some(evidence) => Ok(Some(evidence)),
                None => Err(ProofError::new(65, format!("{}: not a whole evidence file: {text:?}", path.display()))),
            },
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(ProofError::new(74, format!("{}: {e}", path.display()))),
        }
    }
    fn from_text(text: &str) -> Option<Evidence> {
        let mut lines = text.strip_suffix('\n')?.split('\n');
        let mut values = [""; FIELDS.len()];
        for (value, name) in values.iter_mut().zip(FIELDS) {
            *value = lines.next()?.strip_prefix(name)?.strip_prefix('\t')?;
        }
        if lines.next().is_some() {
            return None;
        }
        let [phase, epoch, ordinal, call, file, offset, length, written, calls] = values;
        let optional = |text: &str| if text == "-" { Some(None) } else { text.parse::<u64>().ok().map(Some) };
        let write = match (optional(offset)?, optional(length)?, optional(written)?) {
            (None, None, None) => None,
            (Some(offset), Some(length), Some(written)) => Some((offset, length, written)),
            _ => return None,
        };
        Some(Evidence {
            phase: Phase::NAMES.iter().find(|(_, name)| *name == phase)?.0,
            epoch_id: epoch.parse().ok()?,
            ordinal: ordinal.parse().ok()?,
            call: call.to_owned(),
            file: file.to_owned(),
            write,
            calls: optional(calls)?,
        })
    }
}
