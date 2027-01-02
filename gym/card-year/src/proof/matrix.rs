// lane: proof-matrix
//! The topology matrix (`proof-design.md` §7).

use super::args::EpochSelection;
use super::attack_cmd::{ended_by, failed_case};
use super::compare::compare_with;
use super::determinism::{empty_dir, run_and_read, same_epochs};
use super::epochs::Epochs;
use super::fixtures::{fixture, read, write_golden_files_together, Golden, Stream};
use super::memory::{run_in_memory, MemoryRun, MemorySubject};
use super::predict::{self, PaymentModel};
use super::run_cmd::topology_line;
use super::rundir::{link_stream, EXPORT};
use super::{pool, CommandEnd, ProofError, Scale, Suite, SuiteContext, SuiteReport};
use crate::run::files::{DLQ, EGRESS};
use crate::run::{run_constants, Topology};
use std::io::Write;
use std::path::Path;

/// One cell of the matrix over one stream. `None` leaves the engine's default.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Cell {
    /// Stage sizes.
    pub partition: &'static [usize],
    /// Records per batch.
    pub batch_size: Option<usize>,
    /// Records per ring.
    pub ring_capacity: Option<usize>,
    /// Ownership verification.
    pub verify_ownership: bool,
}

/// Stage sizes as the command line writes them, `2,1`.
fn sizes(partition: &[usize]) -> String {
    partition.iter().map(usize::to_string).collect::<Vec<_>>().join(",")
}

impl Cell {
    /// The topology to assemble.
    // @spec NC-GYM-CARD-PROOF-165, NC-GYM-CARD-PROOF-166
    pub fn topology(&self) -> Topology {
        Topology {
            partition: Some(self.partition.to_vec()),
            batch_size: self.batch_size,
            ring_capacity: self.ring_capacity,
            verify_ownership: self.verify_ownership,
        }
    }

    /// The cell's name, `2,1/b7/r2/v1`, with `-` for a value left to the engine.
    pub fn name(&self) -> String {
        let value = |v: Option<usize>| v.map_or("-".to_owned(), |v| v.to_string());
        format!("{}/b{}/r{}/v{}", sizes(self.partition), value(self.batch_size), value(self.ring_capacity), u8::from(self.verify_ownership))
    }
}

/// The partitions of the matrix over the streams of one number of operators.
struct Partitions {
    /// Every composition of the operators. The first is one stage of them all.
    all: &'static [&'static [usize]],
    /// Those of the product at `fast`: two stages, and a stage for each operator.
    corners: [&'static [usize]; 2],
}

/// Below rules version 5 a chain has three operators.
const OF_THREE: Partitions = Partitions { all: &[&[3], &[2, 1], &[1, 2], &[1, 1, 1]], corners: [&[2, 1], &[1, 1, 1]] };
/// From rules version 5 on it has four.
const OF_FOUR: Partitions = Partitions {
    all: &[&[4], &[3, 1], &[2, 2], &[1, 3], &[2, 1, 1], &[1, 2, 1], &[1, 1, 2], &[1, 1, 1, 1]],
    corners: [&[3, 1], &[1, 1, 1, 1]],
};

const fn partitions(rules_version: u32) -> Partitions {
    if rules_version >= 5 { OF_FOUR } else { OF_THREE }
}

/// The partitions that also run as processes over real files, for a stream of this rules version (PROOF-173, PROOF-1258).
// @spec NC-GYM-CARD-PROOF-173, NC-GYM-CARD-PROOF-1258
pub fn process_partitions(rules_version: u32) -> Vec<&'static [usize]> {
    let Partitions { all, corners } = partitions(rules_version);
    [&all[..1], &corners].concat()
}

/// The cells of one stream of this rules version at a scale (PROOF-165, PROOF-166, PROOF-1254, PROOF-1255). At `fast` two of the
/// default cells equal a cell of the product under the engine's present defaults, and run all the same.
// @spec NC-GYM-CARD-PROOF-165, NC-GYM-CARD-PROOF-166, NC-GYM-CARD-PROOF-1254, NC-GYM-CARD-PROOF-1255
pub fn cells(scale: Scale, rules_version: u32) -> Vec<Cell> {
    let Partitions { all, corners } = partitions(rules_version);
    let mut cells = Vec::new();
    let mut product = |partitions: &[&'static [usize]], batches: &[usize], rings: &[usize]| {
        for &partition in partitions {
            // A single stage has no ring.
            let rings = if partition.len() == 1 { &[1024] } else { rings };
            for &batch in batches {
                for &ring in rings {
                    for verify_ownership in [false, true] {
                        cells.push(Cell { partition, batch_size: Some(batch), ring_capacity: Some(ring), verify_ownership });
                    }
                }
            }
        }
    };
    if scale == Scale::Fast {
        product(&corners, &[1, 4096], &[1, 1024]);
        cells.extend(all.iter().map(|&partition| Cell { partition, batch_size: None, ring_capacity: None, verify_ownership: false }));
        // The one verified cell in which every operator is compared with every other: between stages the engine
        // leaves out the bytes that operators of other stages own.
        cells.push(Cell { partition: all[0], batch_size: None, ring_capacity: None, verify_ownership: true });
    } else {
        product(all, &[1, 7, 4096], &[1, 2, 1024]);
    }
    cells
}

/// The streams of a scale (PROOF-170 to PROOF-172, PROOF-618, PROOF-619, PROOF-1090, PROOF-1228, PROOF-1268).
// @spec NC-GYM-CARD-PROOF-170, NC-GYM-CARD-PROOF-171, NC-GYM-CARD-PROOF-172, NC-GYM-CARD-PROOF-618, NC-GYM-CARD-PROOF-619, NC-GYM-CARD-PROOF-1090, NC-GYM-CARD-PROOF-1228, NC-GYM-CARD-PROOF-1268
pub fn streams(scale: Scale) -> Vec<&'static str> {
    let mut streams = vec!["golden", "hostile", "dense"];
    if scale >= Scale::Release {
        streams.extend(["dense-hostile", "payments", "fees", "expiry"]);
    }
    streams.extend(["hostile-payments", "limits"]);
    if scale >= Scale::Long {
        streams.push("slice");
    }
    streams
}

/// The rules version of a stream of the suite.
fn rules_version(stream: &str) -> u32 {
    fixture(stream).map_or(1, |f| f.params.rules.version())
}

/// The failure of a stream over which another number of cells ran than its matrix has (PROOF-167, PROOF-1256).
// @spec NC-GYM-CARD-PROOF-167, NC-GYM-CARD-PROOF-1256
pub fn wrong_cell_count(stream: &str, scale: Scale, ran: usize) -> Option<String> {
    // Written down here, not taken from `cells`: the count guards that list.
    let required = match (scale, rules_version(stream)) {
        (Scale::Fast, ..=4) => 21,
        (_, ..=4) => 60,
        (Scale::Fast, _) => 25,
        _ => 132,
    };
    (ran != required).then(|| format!("{stream}: {ran} cells ran, {required} required at scale {}", scale.name()))
}

/// What the cells of a stream have to equal (§7, *Equality*).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expectation {
    /// The committed goldens (PROOF-168).
    Committed,
    /// A separate run with all operators in one stage and default settings, which is no cell (PROOF-169, PROOF-1257).
    SeparateRun,
}

/// The streams with committed goldens.
const COMMITTED: [&str; 2] = ["golden", "hostile"];

/// The expectation of a stream.
// @spec NC-GYM-CARD-PROOF-168, NC-GYM-CARD-PROOF-169
pub fn expectation(stream: &str) -> Expectation {
    if COMMITTED.contains(&stream) {
        Expectation::Committed
    } else {
        Expectation::SeparateRun
    }
}

/// The names of the outputs of a cell that differ from the expected ones: `egress`, `dlq`, `export`, `digest` (PROOF-168, PROOF-169).
// @spec NC-GYM-CARD-PROOF-168, NC-GYM-CARD-PROOF-169
pub fn differing_outputs(expected: &Golden, found: &Golden) -> Vec<&'static str> {
    let outputs = [
        ("egress", expected.egress == found.egress),
        ("dlq", expected.dlq == found.dlq),
        ("export", expected.export == found.export),
        ("digest", expected.digest == found.digest),
    ];
    outputs.into_iter().filter(|(_, equal)| !equal).map(|(name, _)| name).collect()
}

/// The failure of a generated ingress that is not the golden one (PROOF-266).
fn changed_ingress(golden: &Golden, ingress: &[u8; 32]) -> Option<String> {
    (golden.ingress != *ingress).then(|| "the ingress differs from its committed SHA-256: the generator changed, so nothing the pipeline wrote was compared".to_owned())
}

/// The failures of a run over a stream with goldens. When the ingress differs, that is the one failure and
/// `outputs` is not asked for (PROOF-266).
// @spec NC-GYM-CARD-PROOF-266
pub fn golden_failures(golden: &Golden, ingress: &[u8; 32], outputs: impl FnOnce() -> Result<Golden, ProofError>) -> Result<Vec<String>, ProofError> {
    if let Some(failure) = changed_ingress(golden, ingress) {
        return Ok(vec![failure]);
    }
    let found = outputs()?;
    Ok(differing_outputs(golden, &found).into_iter().map(|name| format!("{name} differs from the committed golden")).collect())
}

/// What a run left, and the topology it ran with.
#[derive(Clone, Debug)]
struct Observed {
    /// The hashes of its outputs.
    outputs: Golden,
    /// A line for every barrier.
    epochs: Epochs,
    /// The [`topology_line`] of the values the engine's builder was given.
    topology: Option<String>,
}

/// A case and what it left.
type Ran<C> = (C, Result<Observed, ProofError>);

/// How a list of cases is worked through: [`pool::run_cases`], or one after another in a test.
type Pool<C> = fn(Vec<C>, &(dyn Fn(C) -> Ran<C> + Sync)) -> Vec<Ran<C>>;

fn on_threads<C: Send>(cases: Vec<C>, run: &(dyn Fn(C) -> Ran<C> + Sync)) -> Vec<Ran<C>> {
    pool::run_cases(cases, run)
}

/// Runs each cell under its own topology.
fn run_cells(cells: Vec<Cell>, pool: Pool<Cell>, run: &(dyn Fn(&Topology) -> Result<Observed, ProofError> + Sync)) -> Vec<Ran<Cell>> {
    pool(cells, &|cell| (cell, pool::guarded(|| run(&cell.topology()))))
}

/// Why the outputs of a case are not the expected ones, `None` when they are.
fn case_failure(expected: &Golden, ran: &Result<Observed, ProofError>) -> Option<String> {
    match ran {
        Err(e) => Some(ended_by(e)),
        Ok(found) => {
            let differing = differing_outputs(expected, &found.outputs);
            (!differing.is_empty()).then(|| format!("differs from the expected outputs in: {}", differing.join(", ")))
        }
    }
}

/// The failure of a run whose engine was given another topology than the case names.
// @spec NC-GYM-CARD-PROOF-812
fn wrong_topology(asked: &Topology, found: &Observed) -> Option<String> {
    let line = |line: Option<String>| line.map_or("the engine's default topology".to_owned(), |l| l.trim_end().to_owned());
    let asked = topology_line(asked);
    (found.topology != asked).then(|| format!("asked for: {}; ran with: {}", line(asked), line(found.topology.clone())))
}

fn outputs_of(stream: &Stream, run: &MemoryRun) -> Golden {
    Golden::of(stream.ingress_sha256, &run.egress, &run.dlq, &run.export)
}

/// One run in memory.
fn in_memory(stream: &Stream, topology: &Topology) -> Result<Observed, ProofError> {
    let run = run_in_memory(&stream.manifest, stream.records.clone(), topology, false)?;
    Ok(Observed { outputs: outputs_of(stream, &run), topology: topology_line(&run.topology), epochs: run.epochs })
}

/// The topology of a case that runs as a process.
fn process_topology(partition: &&'static [usize]) -> Topology {
    Topology { partition: Some(partition.to_vec()), ..Topology::default() }
}

/// `card-year run` over a directory of its own. The digest and the topology are those it printed.
fn as_process(stream: &Stream, partition: &'static [usize], context: &SuiteContext) -> Result<Observed, ProofError> {
    let dir = empty_dir(&context.scratch, &format!("matrix-{}-process-{}", stream.name, sizes(partition).replace(',', "-")))?;
    link_stream(&stream.dir, &dir)?;
    let (digest, stdout) = run_and_read(&context.binary, &dir, &["--partition".to_owned(), sizes(partition)]).map_err(|e| ProofError::new(1, e))?;
    Ok(Observed {
        outputs: Golden { digest, ..Golden::of(stream.ingress_sha256, &read(&dir.join(EGRESS))?, &read(&dir.join(DLQ))?, &read(&dir.join(EXPORT))?) },
        epochs: Epochs::read(&dir)?,
        topology: stdout.split_inclusive('\n').find(|line| line.starts_with("topology ")).map(str::to_owned),
    })
}

/// The assertion that a run had the topology of its case.
const TOPOLOGY: &str = "topology-witnessed";
/// The assertion that a run left the same `epoch` lines as the separate run.
const EPOCHS: &str = "epochs-equal";

/// Enters cases into the report. Each has the id `<stream>:<name>`, which `--case` takes, and passes when its outputs,
/// its `epoch` lines and the topology its run witnessed are the expected ones.
// @spec NC-GYM-CARD-PROOF-812, NC-GYM-CARD-PROOF-813
fn enter<C>(
    report: &mut SuiteReport,
    assertion: &str,
    stream: &str,
    expected: &Expected,
    ran: &[Ran<C>],
    name: impl Fn(&C) -> String,
    topology: impl Fn(&C) -> Topology,
) {
    for (case, found) in ran {
        let mut checks = vec![(assertion, case_failure(&expected.outputs, found))];
        if let Ok(found) = found {
            checks.push((TOPOLOGY, wrong_topology(&topology(case), found)));
            checks.push((EPOCHS, same_epochs(&expected.epochs, &found.epochs).err()));
        }
        if checks.iter().all(|(_, failure)| failure.is_none()) {
            report.cases_passed += 1;
        } else {
            report.cases_failed += 1;
        }
        let id = format!("{stream}:{}", name(case));
        let command = format!("card-year attack matrix --scale {} --case {id}", report.scale.name());
        for (assertion, failure) in checks {
            report.assert(assertion, failure.is_none(), || format!("{id}: {}; {command}", failure.unwrap_or_default()));
        }
    }
}

fn process_name(partition: &&'static [usize]) -> String {
    format!("process/{}", sizes(partition))
}

/// What the cases of a stream have to equal.
struct Expected {
    /// The committed goldens, or the outputs of the separate run.
    outputs: Golden,
    /// The `epoch` lines of the separate run. No golden holds any.
    epochs: Epochs,
}

/// The topology of the separate run over a stream of this rules version: every operator in one stage, and the engine's defaults.
// @spec NC-GYM-CARD-PROOF-169, NC-GYM-CARD-PROOF-1257
fn separate_topology(rules_version: u32) -> Topology {
    Topology { partition: Some(partitions(rules_version).all[0].to_vec()), ..Topology::default() }
}

/// A stream and what its cases have to equal.
fn prepare(name: &'static str, fixtures: &Path, context: &SuiteContext) -> Result<(Stream, Expected), ProofError> {
    let stream = Stream::load(name, &empty_dir(&context.scratch, &format!("matrix-{name}"))?)?;
    let separate = in_memory(&stream, &separate_topology(stream.manifest.rules_version()))?;
    let outputs = match expectation(name) {
        Expectation::SeparateRun => separate.outputs,
        Expectation::Committed => Golden::read_from(&fixtures.join(name))?,
    };
    Ok((stream, Expected { outputs, epochs: separate.epochs }))
}

/// `attack matrix` (PROOF-165 to PROOF-173, PROOF-812, PROOF-813). Its assertions are `ingress-equal`,
/// `cells-equal`, `processes-equal`, `topology-witnessed`, `epochs-equal` and `cell-count`.
// @spec NC-GYM-CARD-PROOF-165, NC-GYM-CARD-PROOF-166, NC-GYM-CARD-PROOF-167, NC-GYM-CARD-PROOF-168, NC-GYM-CARD-PROOF-169, NC-GYM-CARD-PROOF-170, NC-GYM-CARD-PROOF-171, NC-GYM-CARD-PROOF-172, NC-GYM-CARD-PROOF-173, NC-GYM-CARD-PROOF-524, NC-GYM-CARD-PROOF-812, NC-GYM-CARD-PROOF-813
pub fn matrix(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    matrix_against(&Golden::root(), context)
}

/// [`matrix`] with the committed goldens read below `fixtures`.
// @spec NC-GYM-CARD-PROOF-860
pub fn matrix_against(fixtures: &Path, context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    let scale = context.scale;
    let mut report = SuiteReport::new(Suite::Matrix, scale);
    report.single_case = context.case.is_some();
    let wanted = |stream: &str, name: String| context.case.as_ref().is_none_or(|case| *case == format!("{stream}:{name}"));
    let mut planned = (0, 0);
    for name in streams(scale) {
        let version = rules_version(name);
        let cells: Vec<Cell> = cells(scale, version).into_iter().filter(|c| wanted(name, c.name())).collect();
        let processes: Vec<_> = process_partitions(version).into_iter().filter(|p| wanted(name, process_name(p))).collect();
        if cells.is_empty() && processes.is_empty() {
            continue;
        }
        planned = (planned.0 + cells.len() as u64, planned.1 + processes.len() as u64);
        let (stream, expected) = match prepare(name, fixtures, context) {
            Ok(prepared) => prepared,
            // What the cases of a stream share belongs to each of them.
            Err(e) => {
                let names = cells.iter().map(Cell::name).chain(processes.iter().map(process_name));
                names.for_each(|case| failed_case(&mut report, &format!("{name}:{case}"), &e));
                continue;
            }
        };
        if expectation(name) == Expectation::Committed {
            let changed = changed_ingress(&expected.outputs, &stream.ingress_sha256);
            let failed = changed.is_some();
            report.assert("ingress-equal", !failed, || format!("{name}: {}", changed.unwrap_or_default()));
            if failed {
                continue;
            }
        }
        let ran = run_cells(cells, on_threads, &|topology| in_memory(&stream, topology));
        enter(&mut report, "cells-equal", name, &expected, &ran, Cell::name, Cell::topology);
        if context.case.is_none() {
            let wrong = wrong_cell_count(name, scale, ran.len());
            report.assert("cell-count", wrong.is_none(), || wrong.unwrap_or_default());
        }
        let ran = on_threads(processes, &|partition| (partition, pool::guarded(|| as_process(&stream, partition, context))));
        enter(&mut report, "processes-equal", name, &expected, &ran, process_name, process_topology);
    }
    match &context.case {
        Some(case) if planned == (0, 0) => return Err(ProofError::usage(format!("matrix has no case {case:?} at scale {}", scale.name()))),
        Some(_) => {}
        None => {
            let all = streams(scale);
            report.floor("ingress-equal", all.iter().filter(|s| expectation(s) == Expectation::Committed).count() as u64);
            report.floor("cell-count", all.len() as u64);
            report.floor("cells-equal", planned.0);
            report.floor("processes-equal", planned.1);
            report.floor(TOPOLOGY, planned.0 + planned.1);
            report.floor(EPOCHS, planned.0 + planned.1);
        }
    }
    Ok(report)
}

/// What `--write-golden` found for one stream.
#[derive(Clone, Debug)]
pub struct Candidate {
    /// `golden` or `hostile`.
    pub name: &'static str,
    /// Every cell, with a name for the report.
    pub cells: Vec<(String, Golden)>,
    /// What speaks against the new outputs besides a cell that differs: a disagreement of the oracle at a barrier, or a
    /// cell with other `epoch` lines or another topology than its own.
    pub disagreement: Option<String>,
}

/// Runs every cell of the matrix of `scale` over a stream, and compares a run with `model`, which must not
/// have seen a record, at every barrier. That run has to give the outputs of the cells as well.
// @spec NC-GYM-CARD-PROOF-267
pub fn candidate(name: &'static str, stream: &Stream, scale: Scale, model: &mut dyn PaymentModel) -> Result<Candidate, ProofError> {
    let ran = run_cells(cells(scale, stream.manifest.rules_version()), on_threads, &|topology| in_memory(stream, topology));
    let run = run_in_memory(&stream.manifest, stream.records.clone(), &Topology::default(), true)?;
    let compared = outputs_of(stream, &run);
    let (mut outputs, mut problems) = (Vec::new(), Vec::new());
    for (cell, found) in ran {
        let found = found.map_err(|e| ProofError::new(e.exit, format!("cell {}: {e}", cell.name())))?;
        let wrong = [wrong_topology(&cell.topology(), &found), same_epochs(&run.epochs, &found.epochs).err()];
        problems.extend(wrong.into_iter().flatten().map(|why| format!("cell {}: {why}", cell.name())));
        outputs.push((cell.name(), found.outputs));
    }
    let mut subject = MemorySubject { ingress: stream.records.clone(), run };
    let comparison = compare_with(model, &run_constants(&stream.manifest)?, &mut subject, &EpochSelection::All)?;
    if !comparison.passed() {
        problems.push(format!("the oracle disagrees: {}", comparison.render(&subject, stream.manifest.rules_version())?));
    } else if outputs.iter().any(|(_, o)| *o != compared) {
        problems.push("the run the oracle was compared with does not give the outputs of the cells".to_owned());
    }
    let disagreement = (!problems.is_empty()).then(|| problems.join("; "));
    Ok(Candidate { name, cells: outputs, disagreement })
}

/// Writes the goldens of all candidates below `fixtures`, or, when any cell of any of them differs from
/// another, the oracle disagrees or a file cannot be written, none (PROOF-267, PROOF-480, PROOF-481, PROOF-814).
// @spec NC-GYM-CARD-PROOF-267, NC-GYM-CARD-PROOF-480, NC-GYM-CARD-PROOF-481, NC-GYM-CARD-PROOF-814
pub fn write_agreed(fixtures: &Path, candidates: &[Candidate], out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let mut end = CommandEnd::default();
    let mut agreed = Vec::new();
    for Candidate { name, cells, disagreement } in candidates {
        let Some((first, outputs)) = cells.first() else {
            end.failed.push(format!("{name}: no cell ran"));
            continue;
        };
        for (cell, other) in cells.iter().filter(|(_, o)| o != outputs) {
            let mut differing = differing_outputs(outputs, other);
            if outputs.ingress != other.ingress {
                differing.insert(0, "ingress");
            }
            end.failed.push(format!("{name}: cell {cell} differs from cell {first} in: {}", differing.join(", ")));
        }
        if let Some(disagreement) = disagreement {
            end.failed.push(format!("{name}: {disagreement}"));
        }
        agreed.push((name, cells.len(), outputs));
    }
    let printed = |e: std::io::Error| ProofError::new(74, format!("standard output: {e}"));
    if end.failed.is_empty() {
        let goldens: Vec<_> = agreed.iter().map(|(name, _, outputs)| (fixtures.join(name), **outputs)).collect();
        if let Err(e) = write_golden_files_together(&goldens) {
            end.failed.push(e.to_string());
        }
    }
    if !end.failed.is_empty() {
        writeln!(out, "goldens not written").map_err(printed)?;
        return Ok(end);
    }
    for (name, cells, _) in agreed {
        writeln!(out, "{name}: {cells} cells and the oracle agree, goldens written").map_err(printed)?;
    }
    Ok(end)
}

/// [`write_agreed`] for streams of which some may have ended with an error, of a cell or of the oracle. Then nothing is
/// written, and the error is a failure of the command: it exits 1, whatever the error's own code is (PROOF-480).
// @spec NC-GYM-CARD-PROOF-480, NC-GYM-CARD-PROOF-815
pub fn write_if_all_ended(fixtures: &Path, found: Vec<(&'static str, Result<Candidate, ProofError>)>, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let (mut candidates, mut failed) = (Vec::new(), Vec::new());
    for (name, result) in found {
        match result {
            Ok(candidate) => candidates.push(candidate),
            Err(e) => failed.push(format!("{name}: {}", ended_by(&e))),
        }
    }
    if failed.is_empty() {
        return write_agreed(fixtures, &candidates, out);
    }
    writeln!(out, "goldens not written").map_err(|e| ProofError::new(74, format!("standard output: {e}")))?;
    Ok(CommandEnd { failed, ..CommandEnd::default() })
}

/// `attack matrix --write-golden` with the cells of `scale`: refuses unless all cells and the oracle agree (§3, *Goldens*).
// @spec NC-GYM-CARD-PROOF-267, NC-GYM-CARD-PROOF-268, NC-GYM-CARD-PROOF-480, NC-GYM-CARD-PROOF-481
pub fn write_golden(scale: Scale, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let new = |name| {
        let stream = Stream::load(name, &empty_dir(Path::new("target/tmp"), &format!("write-golden-{name}"))?)?;
        candidate(name, &stream, scale, &mut predict::model(&stream.manifest)?)
    };
    write_if_all_ended(&Golden::root(), COMMITTED.map(|name| (name, new(name))).into(), out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    fn one_after_another<C: Copy>(cases: Vec<C>, run: &(dyn Fn(C) -> Ran<C> + Sync)) -> Vec<Ran<C>> {
        cases.into_iter().map(run).collect()
    }

    fn golden(n: u8) -> Golden {
        Golden { ingress: [n; 32], egress: [n; 32], dlq: [n; 32], export: [n; 32], digest: [n; 32] }
    }

    fn epochs(root: u8) -> Epochs {
        use super::super::epochs::{EpochLine, Mark};
        let line = |epoch_id| EpochLine { mark: Mark::Closed, life: 0, epoch_id, ingress: 9 * epoch_id, egress: epoch_id, dlq: 0, state_root: [root; 32], header: [7; 128] };
        Epochs { lives: vec![], applied: Vec::new(), epochs: vec![line(1), line(2)] }
    }

    fn observed(n: u8, topology: &Topology) -> Observed {
        Observed { outputs: golden(n), epochs: epochs(1), topology: topology_line(topology) }
    }

    fn report_of(found: Observed) -> SuiteReport {
        let mut report = SuiteReport::new(Suite::Matrix, Scale::Fast);
        let cell = Cell { partition: &[2, 1], batch_size: Some(7), ring_capacity: None, verify_ownership: true };
        enter(&mut report, "cells-equal", "dense", &Expected { outputs: golden(1), epochs: epochs(1) }, &[(cell, Ok(found))], Cell::name, Cell::topology);
        report
    }

    // @spec NC-GYM-CARD-PROOF-812, NC-GYM-CARD-PROOF-813
    #[test]
    fn a_cell_fails_for_another_output_another_barrier_or_any_other_topology_than_its_own() {
        let asked = Topology { partition: Some(vec![2, 1]), batch_size: Some(7), ring_capacity: None, verify_ownership: true };
        let right = observed(1, &asked);
        let report = report_of(right.clone());
        assert_eq!((report.cases_passed, report.cases_failed, report.failures.len()), (1, 0, 0));
        let mut wrong = vec![("cells-equal", observed(2, &asked)), (EPOCHS, Observed { epochs: epochs(2), ..right.clone() })];
        let mut short = epochs(1);
        short.epochs.pop();
        wrong.push((EPOCHS, Observed { epochs: short, ..right.clone() }));
        for other in [
            Topology::default(),
            Topology { partition: Some(vec![1, 2]), ..asked.clone() },
            Topology { batch_size: None, ..asked.clone() },
            Topology { ring_capacity: Some(1024), ..asked.clone() },
            Topology { verify_ownership: false, ..asked.clone() },
        ] {
            wrong.push((TOPOLOGY, observed(1, &other)));
        }
        for (assertion, found) in wrong {
            let report = report_of(found);
            assert_eq!((report.cases_passed, report.cases_failed, report.failures.len()), (0, 1, 1), "{:?}", report.failures);
            assert!(report.failures[0].starts_with("dense:2,1/b7/r-/v1: "), "{:?}", report.failures);
            for (name, count) in &report.assertions {
                assert_eq!((count.evaluated, count.failed), (1, u64::from(name == assertion)), "{name}");
            }
        }
    }

    /// Every process is held to the expected run by itself: one with another egress fails alone, and three that agree with each
    /// other and not with that run fail all three.
    // @spec NC-GYM-CARD-PROOF-1257, NC-GYM-CARD-PROOF-1258
    #[test]
    fn a_process_with_another_egress_than_the_expected_run_is_a_failed_case_also_when_every_process_has_it() {
        let another = Golden { egress: [2; 32], ..golden(1) };
        let report_of = |egress_differs: [bool; 3]| {
            let processes = process_partitions(5).into_iter().zip(egress_differs);
            let ran: Vec<Ran<&'static [usize]>> = processes
                .map(|(partition, differs)| {
                    let found = observed(1, &process_topology(&partition));
                    (partition, Ok(if differs { Observed { outputs: another, ..found } } else { found }))
                })
                .collect();
            let mut report = SuiteReport::new(Suite::Matrix, Scale::Fast);
            enter(&mut report, "processes-equal", "limits", &Expected { outputs: golden(1), epochs: epochs(1) }, &ran, process_name, process_topology);
            report
        };
        let names = ["4", "3,1", "1,1,1,1"];
        for differs in [[false; 3], [true, false, false], [false, true, false], [false, false, true], [true; 3]] {
            let report = report_of(differs);
            let failed = differs.iter().filter(|d| **d).count() as u64;
            assert_eq!((report.cases_passed, report.cases_failed), (3 - failed, failed), "{differs:?}");
            let count = &report.assertions["processes-equal"];
            assert_eq!((count.evaluated, count.failed), (3, failed), "{differs:?}");
            let expected = names.iter().zip(differs).filter(|(_, d)| *d).map(|(name, _)| format!("limits:process/{name}: differs from the expected outputs in: egress; "));
            assert!(report.failures.len() as u64 == failed && report.failures.iter().zip(expected).all(|(f, e)| f.starts_with(&e)), "{:?}", report.failures);
        }
    }

    // @spec NC-GYM-CARD-PROOF-1091
    #[test]
    fn a_cell_over_fees_whose_export_has_another_late_fee_on_one_statement_is_a_failed_case() {
        let stream = Stream::load("fees", &super::super::probe::toy::scratch("matrix-one-late-fee").join("fees")).unwrap();
        let cell = Cell { partition: &[2, 1], batch_size: Some(7), ring_capacity: Some(2), verify_ownership: false };
        let run = run_in_memory(&stream.manifest, stream.records.clone(), &cell.topology(), false).unwrap();
        let separate = in_memory(&stream, &Topology { partition: Some(vec![3]), ..Topology::default() }).unwrap();
        let report_of = |export: Vec<u8>| {
            let found = Observed { outputs: outputs_of(&stream, &MemoryRun { export, ..run.clone() }), topology: topology_line(&run.topology), epochs: run.epochs.clone() };
            let mut report = SuiteReport::new(Suite::Matrix, Scale::Release);
            enter(&mut report, "cells-equal", "fees", &Expected { outputs: separate.outputs, epochs: separate.epochs.clone() }, &[(cell, Ok(found))], Cell::name, Cell::topology);
            report
        };
        let sound = report_of(run.export.clone());
        assert_eq!((sound.cases_passed, sound.cases_failed), (1, 0), "{:?}", sound.failures);

        // The slots stand behind the header page of the export. `late_fee` is at byte 42 of a STATEMENT slot.
        let constants = run_constants(&stream.manifest).unwrap();
        let mut export = run.export.clone();
        let fee = constants.slots(crate::wire::SlotKind::Statement).map(|slot| 4096 + slot as usize * 64 + 42).find(|&at| export[at..at + 2] != [0, 0]).expect("a late fee");
        export[fee] ^= 1;
        let report = report_of(export);
        assert_eq!((report.cases_passed, report.cases_failed), (0, 1));
        let [failure] = report.failures.as_slice() else { panic!("{:?}", report.failures) };
        assert!(failure.starts_with("fees:2,1/b7/r2/v0: ") && failure.contains("in: export, digest"), "{failure}");
    }

    // @spec NC-GYM-CARD-PROOF-1230
    #[test]
    fn a_cell_over_expiry_whose_export_has_another_second_at_one_expiry_is_a_failed_case() {
        let stream = Stream::load("expiry", &super::super::probe::toy::scratch("matrix-one-expiry").join("expiry")).unwrap();
        let cell = Cell { partition: &[2, 1], batch_size: Some(7), ring_capacity: Some(2), verify_ownership: false };
        let run = run_in_memory(&stream.manifest, stream.records.clone(), &cell.topology(), false).unwrap();
        let separate = in_memory(&stream, &Topology { partition: Some(vec![3]), ..Topology::default() }).unwrap();
        let report_of = |export: Vec<u8>| {
            let found = Observed { outputs: outputs_of(&stream, &MemoryRun { export, ..run.clone() }), topology: topology_line(&run.topology), epochs: run.epochs.clone() };
            let mut report = SuiteReport::new(Suite::Matrix, Scale::Release);
            enter(&mut report, "cells-equal", "expiry", &Expected { outputs: separate.outputs, epochs: separate.epochs.clone() }, &[(cell, Ok(found))], Cell::name, Cell::topology);
            report
        };
        let sound = report_of(run.export.clone());
        assert_eq!((sound.cases_passed, sound.cases_failed), (1, 0), "{:?}", sound.failures);

        // The slots stand behind the header page of the export. An APPROVAL slot has `state` at byte 48, 4 for `EXPIRED`,
        // and `settled_s` at byte 60.
        let constants = run_constants(&stream.manifest).unwrap();
        let slot = constants.slots(crate::wire::SlotKind::Approval).map(|slot| 4096 + slot as usize * 64).find(|&at| run.export[at + 48] == 4).expect("an expired approval");
        let second = u32::from_le_bytes(run.export[slot + 60..slot + 64].try_into().unwrap());
        for wrong in [second - 1, second + 1] {
            let mut export = run.export.clone();
            export[slot + 60..slot + 64].copy_from_slice(&wrong.to_le_bytes());
            let report = report_of(export);
            assert_eq!((report.cases_passed, report.cases_failed), (0, 1));
            let [failure] = report.failures.as_slice() else { panic!("{:?}", report.failures) };
            assert!(failure.starts_with("expiry:2,1/b7/r2/v0: ") && failure.contains("in: export, digest"), "{failure}");
        }
    }

    /// What a cell over `limits` is held to is a run with all four operators in one stage. Each output that differs, and a
    /// barrier that does, fails the cell.
    // @spec NC-GYM-CARD-PROOF-1257, NC-GYM-CARD-PROOF-1297
    #[test]
    fn a_cell_over_limits_whose_export_has_another_count_of_one_account_is_a_failed_case() {
        let scratch = super::super::probe::toy::scratch("matrix-one-count");
        let context = SuiteContext { scale: Scale::Fast, binary: "no-binary".into(), scratch, case: None };
        let (stream, expected) = prepare("limits", &Golden::root(), &context).unwrap();
        assert_eq!(separate_topology(5), Topology { partition: Some(vec![4]), ..Topology::default() });
        let cell = Cell { partition: &[2, 1, 1], batch_size: Some(7), ring_capacity: Some(2), verify_ownership: false };
        let run = run_in_memory(&stream.manifest, stream.records.clone(), &cell.topology(), false).unwrap();
        let report_of = |run: MemoryRun| {
            let found = Observed { outputs: outputs_of(&stream, &run), topology: topology_line(&run.topology), epochs: run.epochs };
            let mut report = SuiteReport::new(Suite::Matrix, Scale::Release);
            enter(&mut report, "cells-equal", "limits", &expected, &[(cell, Ok(found))], Cell::name, Cell::topology);
            report
        };
        let sound = report_of(run.clone());
        assert_eq!((sound.cases_passed, sound.cases_failed), (1, 0), "{:?}", sound.failures);
        let fails = |run: MemoryRun, named: &str| {
            let report = report_of(run);
            assert_eq!((report.cases_passed, report.cases_failed), (0, 1), "{named}");
            let [failure] = report.failures.as_slice() else { panic!("{named}: {:?}", report.failures) };
            assert!(failure.starts_with("limits:2,1,1/b7/r2/v0: ") && failure.contains(named), "{failure}");
        };

        // The slots stand behind the header page of the export. An AUTH slot has `cycle_requests` at byte 42.
        let constants = run_constants(&stream.manifest).unwrap();
        let counts = constants.slots(crate::wire::SlotKind::Auth).map(|slot| 4096 + slot as usize * 64 + 42);
        let at = counts.clone().find(|&at| run.export[at..at + 2] != [0, 0]).expect("an account that is counted");
        let count = u16::from_le_bytes(run.export[at..at + 2].try_into().unwrap());
        for wrong in [count - 1, count + 1] {
            let mut export = run.export.clone();
            export[at..at + 2].copy_from_slice(&wrong.to_le_bytes());
            fails(MemoryRun { export, ..run.clone() }, "in: export, digest");
        }
        let mut egress = run.egress.clone();
        egress[64] ^= 1;
        fails(MemoryRun { egress, ..run.clone() }, "in: egress, digest");
        fails(MemoryRun { dlq: vec![0; 128], ..run.clone() }, "in: dlq, digest");
        let mut epochs = run.epochs.clone();
        epochs.epochs[200].state_root[0] ^= 1;
        fails(MemoryRun { epochs, ..run.clone() }, "epoch line 200 differs");
    }

    type Shape = (Option<Vec<usize>>, Option<usize>, Option<usize>, bool);

    fn shape(t: &Topology) -> Shape {
        (t.partition.clone(), t.batch_size, t.ring_capacity, t.verify_ownership)
    }

    // @spec NC-GYM-CARD-PROOF-165, NC-GYM-CARD-PROOF-166, NC-GYM-CARD-PROOF-168
    #[test]
    fn every_cell_runs_once_under_its_own_topology_and_is_judged_by_its_own_outputs() {
        for scale in [Scale::Fast, Scale::Release] {
            let seen = Mutex::new(Vec::new());
            let ran = run_cells(cells(scale, 1), one_after_another, &|topology| {
                seen.lock().unwrap().push(shape(topology));
                // The cells with batches of 1 go wrong.
                Ok(observed(if topology.batch_size == Some(1) { 2 } else { 1 }, topology))
            });
            let expected: Vec<Shape> = cells(scale, 1).iter().map(|c| (Some(c.partition.to_vec()), c.batch_size, c.ring_capacity, c.verify_ownership)).collect();
            assert_eq!(*seen.lock().unwrap(), expected);
            for (cell, outputs) in &ran {
                assert_eq!(case_failure(&golden(1), outputs).is_some(), cell.batch_size == Some(1), "{}", cell.name());
            }
            assert_eq!(wrong_cell_count("dense", scale, ran.len()), None);
            assert!(wrong_cell_count("dense", scale, ran[1..].len()).is_some());
        }
    }

    // @spec NC-GYM-CARD-PROOF-168, NC-GYM-CARD-PROOF-169
    #[test]
    fn a_cell_that_ends_with_an_error_fails_with_the_text_of_the_error() {
        let failure = case_failure(&golden(1), &Err(ProofError::new(70, "the handler panicked"))).unwrap();
        assert!(failure.contains("the handler panicked"), "{failure}");
    }

    // @spec NC-GYM-CARD-PROOF-821
    #[test]
    fn a_cell_that_panics_is_a_failed_case_with_the_message_and_the_other_cells_are_judged() {
        let cells = cells(Scale::Fast, 1);
        let bad = cells[1];
        let ran = run_cells(cells.clone(), on_threads, &|topology| {
            assert_ne!(shape(topology), shape(&bad.topology()), "an offset out of range");
            Ok(observed(1, topology))
        });
        let mut report = SuiteReport::new(Suite::Matrix, Scale::Fast);
        enter(&mut report, "cells-equal", "dense", &Expected { outputs: golden(1), epochs: epochs(1) }, &ran, Cell::name, Cell::topology);
        assert_eq!((report.cases_passed, report.cases_failed), (cells.len() as u64 - 1, 1));
        let [failure] = report.failures.as_slice() else { panic!("{:?}", report.failures) };
        assert!(failure.starts_with(&format!("dense:{}: ", bad.name())) && failure.contains("panicked") && failure.contains("an offset out of range"), "{failure}");
    }

    // @spec NC-GYM-CARD-PROOF-165
    #[test]
    fn the_names_of_the_cells_of_a_stream_are_distinct() {
        for scale in [Scale::Fast, Scale::Release] {
            let names: std::collections::BTreeSet<String> = cells(scale, 1).iter().map(Cell::name).collect();
            assert_eq!(names.len(), cells(scale, 1).len());
        }
    }
}
