// lane: proof-matrix
//! The topology matrix (`proof-design.md` §7).

use super::args::EpochSelection;
use super::attack_cmd::{ended_by, failed_case};
use super::compare::compare_with;
use super::determinism::{empty_dir, run_command};
use super::fixtures::{read, Golden, Stream};
use super::memory::{run_in_memory, MemoryRun, MemorySubject};
use super::predict::{self, PaymentModel};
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

/// Every composition of the three operators.
const PARTITIONS: [&[usize]; 4] = [&[3], &[2, 1], &[1, 2], &[1, 1, 1]];

/// The partitions that also run as processes over real files (PROOF-173).
// @spec NC-GYM-CARD-PROOF-173
pub fn process_partitions() -> Vec<&'static [usize]> {
    vec![&[3], &[2, 1], &[1, 1, 1]]
}

/// The cells of one stream at a scale (PROOF-165, PROOF-166). At `fast` two of the four default cells equal
/// a cell of the product under the engine's present defaults, and run all the same.
// @spec NC-GYM-CARD-PROOF-165, NC-GYM-CARD-PROOF-166
pub fn cells(scale: Scale) -> Vec<Cell> {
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
        product(&[&[2, 1], &[1, 1, 1]], &[1, 4096], &[1, 1024]);
        cells.extend(PARTITIONS.map(|partition| Cell { partition, batch_size: None, ring_capacity: None, verify_ownership: false }));
    } else {
        product(&PARTITIONS, &[1, 7, 4096], &[1, 2, 1024]);
    }
    cells
}

/// The streams of a scale (PROOF-170 to PROOF-172, PROOF-618, PROOF-619).
// @spec NC-GYM-CARD-PROOF-170, NC-GYM-CARD-PROOF-171, NC-GYM-CARD-PROOF-172, NC-GYM-CARD-PROOF-618, NC-GYM-CARD-PROOF-619
pub fn streams(scale: Scale) -> Vec<&'static str> {
    let mut streams = vec!["golden", "hostile", "dense"];
    if scale >= Scale::Release {
        streams.extend(["dense-hostile", "payments"]);
    }
    streams.push("hostile-payments");
    if scale >= Scale::Long {
        streams.push("slice");
    }
    streams
}

/// The failure of a stream over which another number of cells ran than its matrix has (PROOF-167).
// @spec NC-GYM-CARD-PROOF-167
pub fn wrong_cell_count(stream: &str, scale: Scale, ran: usize) -> Option<String> {
    // Written down here, not taken from `cells`: the count guards that list.
    let required = if scale == Scale::Fast { 20 } else { 60 };
    (ran != required).then(|| format!("{stream}: {ran} cells ran, {required} required at scale {}", scale.name()))
}

/// What the cells of a stream have to equal (§7, *Equality*).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expectation {
    /// The committed goldens (PROOF-168).
    Committed,
    /// A separate run with the partition `3` and default settings, which is no cell (PROOF-169).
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

/// A case and what it wrote.
type Ran<C> = (C, Result<Golden, ProofError>);

/// How a list of cases is worked through: [`pool::run_cases`], or one after another in a test.
type Pool<C> = fn(Vec<C>, &(dyn Fn(C) -> Ran<C> + Sync)) -> Vec<Ran<C>>;

fn on_threads<C: Send>(cases: Vec<C>, run: &(dyn Fn(C) -> Ran<C> + Sync)) -> Vec<Ran<C>> {
    pool::run_cases(cases, run)
}

/// Runs each cell under its own topology.
fn run_cells(cells: Vec<Cell>, pool: Pool<Cell>, run: &(dyn Fn(&Topology) -> Result<Golden, ProofError> + Sync)) -> Vec<Ran<Cell>> {
    pool(cells, &|cell| (cell, run(&cell.topology())))
}

/// Why a case fails, `None` when its outputs are the expected ones.
fn case_failure(expected: &Golden, ran: &Result<Golden, ProofError>) -> Option<String> {
    match ran {
        Err(e) => Some(ended_by(e)),
        Ok(found) => {
            let differing = differing_outputs(expected, found);
            (!differing.is_empty()).then(|| format!("differs from the expected outputs in: {}", differing.join(", ")))
        }
    }
}

fn outputs_of(stream: &Stream, run: &MemoryRun) -> Golden {
    Golden::of(stream.ingress_sha256, &run.egress, &run.dlq, &run.export)
}

/// The outputs of one run in memory.
fn in_memory(stream: &Stream, topology: &Topology) -> Result<Golden, ProofError> {
    Ok(outputs_of(stream, &run_in_memory(&stream.manifest, stream.records.clone(), topology, false)?))
}

/// The outputs of `card-year run` over a directory of its own. The digest is the one it printed.
fn as_process(stream: &Stream, partition: &'static [usize], context: &SuiteContext) -> Result<Golden, ProofError> {
    let dir = empty_dir(&context.scratch, &format!("matrix-{}-process-{}", stream.name, sizes(partition).replace(',', "-")))?;
    link_stream(&stream.dir, &dir)?;
    let digest = run_command(&context.binary, &dir, &["--partition".to_owned(), sizes(partition)]).map_err(|e| ProofError::new(1, e))?;
    Ok(Golden { digest, ..Golden::of(stream.ingress_sha256, &read(&dir.join(EGRESS))?, &read(&dir.join(DLQ))?, &read(&dir.join(EXPORT))?) })
}

/// Enters cases into the report. Each has the id `<stream>:<name>`, which `--case` takes.
fn enter<C>(report: &mut SuiteReport, assertion: &str, stream: &str, expected: &Golden, ran: &[Ran<C>], name: impl Fn(&C) -> String) {
    for (case, outputs) in ran {
        let failure = case_failure(expected, outputs);
        if failure.is_none() {
            report.cases_passed += 1;
        } else {
            report.cases_failed += 1;
        }
        let id = format!("{stream}:{}", name(case));
        let command = format!("card-year attack matrix --scale {} --case {id}", report.scale.name());
        report.assert(assertion, failure.is_none(), || format!("{id}: {}; {command}", failure.unwrap_or_default()));
    }
}

fn process_name(partition: &&'static [usize]) -> String {
    format!("process/{}", sizes(partition))
}

/// A stream and what its cells have to equal.
fn prepare(name: &'static str, context: &SuiteContext) -> Result<(Stream, Golden), ProofError> {
    let stream = Stream::load(name, &empty_dir(&context.scratch, &format!("matrix-{name}"))?)?;
    let expected = match expectation(name) {
        Expectation::SeparateRun => in_memory(&stream, &Topology { partition: Some(vec![3]), ..Topology::default() })?,
        Expectation::Committed => Golden::read(name)?,
    };
    Ok((stream, expected))
}

/// `attack matrix` (PROOF-165 to PROOF-173). Its assertions are `ingress-equal`, `cells-equal`,
/// `processes-equal` and `cell-count`.
// @spec NC-GYM-CARD-PROOF-165, NC-GYM-CARD-PROOF-166, NC-GYM-CARD-PROOF-167, NC-GYM-CARD-PROOF-168, NC-GYM-CARD-PROOF-169, NC-GYM-CARD-PROOF-170, NC-GYM-CARD-PROOF-171, NC-GYM-CARD-PROOF-172, NC-GYM-CARD-PROOF-173, NC-GYM-CARD-PROOF-524
pub fn matrix(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    let scale = context.scale;
    let mut report = SuiteReport::new(Suite::Matrix, scale);
    report.single_case = context.case.is_some();
    let wanted = |stream: &str, name: String| context.case.as_ref().is_none_or(|case| *case == format!("{stream}:{name}"));
    let mut planned = (0, 0);
    for name in streams(scale) {
        let cells: Vec<Cell> = cells(scale).into_iter().filter(|c| wanted(name, c.name())).collect();
        let processes: Vec<_> = process_partitions().into_iter().filter(|p| wanted(name, process_name(p))).collect();
        if cells.is_empty() && processes.is_empty() {
            continue;
        }
        planned = (planned.0 + cells.len() as u64, planned.1 + processes.len() as u64);
        let (stream, expected) = match prepare(name, context) {
            Ok(prepared) => prepared,
            // What the cases of a stream share belongs to each of them.
            Err(e) => {
                let names = cells.iter().map(Cell::name).chain(processes.iter().map(process_name));
                names.for_each(|case| failed_case(&mut report, &format!("{name}:{case}"), &e));
                continue;
            }
        };
        if expectation(name) == Expectation::Committed {
            let changed = changed_ingress(&expected, &stream.ingress_sha256);
            let failed = changed.is_some();
            report.assert("ingress-equal", !failed, || format!("{name}: {}", changed.unwrap_or_default()));
            if failed {
                continue;
            }
        }
        let ran = run_cells(cells, on_threads, &|topology| in_memory(&stream, topology));
        enter(&mut report, "cells-equal", name, &expected, &ran, Cell::name);
        if context.case.is_none() {
            let wrong = wrong_cell_count(name, scale, ran.len());
            report.assert("cell-count", wrong.is_none(), || wrong.unwrap_or_default());
        }
        let ran = on_threads(processes, &|partition| (partition, as_process(&stream, partition, context)));
        enter(&mut report, "processes-equal", name, &expected, &ran, process_name);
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
    /// The oracle's first disagreement with the new outputs, `None` when it agrees at every barrier.
    pub disagreement: Option<String>,
}

/// Runs every cell of the matrix of `scale` over a stream, and compares a run with `model`, which must not
/// have seen a record, at every barrier. That run has to give the outputs of the cells as well.
// @spec NC-GYM-CARD-PROOF-267
pub fn candidate(name: &'static str, stream: &Stream, scale: Scale, model: &mut dyn PaymentModel) -> Result<Candidate, ProofError> {
    let mut outputs = Vec::new();
    for (cell, ran) in run_cells(cells(scale), on_threads, &|topology| in_memory(stream, topology)) {
        outputs.push((cell.name(), ran?));
    }
    let run = run_in_memory(&stream.manifest, stream.records.clone(), &Topology::default(), true)?;
    let compared = outputs_of(stream, &run);
    let mut subject = MemorySubject { ingress: stream.records.clone(), run };
    let comparison = compare_with(model, &run_constants(&stream.manifest)?, &mut subject, &EpochSelection::All)?;
    let disagreement = if !comparison.passed() {
        Some(comparison.render(&subject, stream.manifest.rules_version())?)
    } else if outputs.iter().any(|(_, o)| *o != compared) {
        Some("the run the oracle was compared with does not give the outputs of the cells".to_owned())
    } else {
        None
    };
    Ok(Candidate { name, cells: outputs, disagreement })
}

/// Writes the goldens of all candidates below `fixtures`, or, when any cell of any of them differs from
/// another or the oracle disagrees, none (PROOF-267, PROOF-480, PROOF-481).
// @spec NC-GYM-CARD-PROOF-267, NC-GYM-CARD-PROOF-480, NC-GYM-CARD-PROOF-481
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
            end.failed.push(format!("{name}: the oracle disagrees: {disagreement}"));
        }
        agreed.push((name, cells.len(), outputs));
    }
    let printed = |e: std::io::Error| ProofError::new(74, format!("standard output: {e}"));
    if !end.failed.is_empty() {
        writeln!(out, "goldens not written").map_err(printed)?;
        return Ok(end);
    }
    for (name, cells, outputs) in agreed {
        outputs.write_golden_files(&fixtures.join(name))?;
        writeln!(out, "{name}: {cells} cells and the oracle agree, goldens written").map_err(printed)?;
    }
    Ok(end)
}

/// `attack matrix --write-golden` with the cells of `scale`: refuses unless all cells and the oracle agree (§3, *Goldens*).
// @spec NC-GYM-CARD-PROOF-267, NC-GYM-CARD-PROOF-268, NC-GYM-CARD-PROOF-480, NC-GYM-CARD-PROOF-481
pub fn write_golden(scale: Scale, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let scratch = Path::new("target/tmp");
    let mut candidates = Vec::new();
    for name in COMMITTED {
        let stream = Stream::load(name, &empty_dir(scratch, &format!("write-golden-{name}"))?)?;
        let mut model = predict::model(&stream.manifest)?;
        candidates.push(candidate(name, &stream, scale, &mut model)?);
    }
    write_agreed(&Golden::root(), &candidates, out)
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

    type Shape = (Option<Vec<usize>>, Option<usize>, Option<usize>, bool);

    fn shape(t: &Topology) -> Shape {
        (t.partition.clone(), t.batch_size, t.ring_capacity, t.verify_ownership)
    }

    // @spec NC-GYM-CARD-PROOF-165, NC-GYM-CARD-PROOF-166, NC-GYM-CARD-PROOF-168
    #[test]
    fn every_cell_runs_once_under_its_own_topology_and_is_judged_by_its_own_outputs() {
        for scale in [Scale::Fast, Scale::Release] {
            let seen = Mutex::new(Vec::new());
            let ran = run_cells(cells(scale), one_after_another, &|topology| {
                seen.lock().unwrap().push(shape(topology));
                // The cells with batches of 1 go wrong.
                Ok(golden(if topology.batch_size == Some(1) { 2 } else { 1 }))
            });
            let expected: Vec<Shape> = cells(scale).iter().map(|c| (Some(c.partition.to_vec()), c.batch_size, c.ring_capacity, c.verify_ownership)).collect();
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

    // @spec NC-GYM-CARD-PROOF-165
    #[test]
    fn the_names_of_the_cells_of_a_stream_are_distinct() {
        for scale in [Scale::Fast, Scale::Release] {
            let names: std::collections::BTreeSet<String> = cells(scale).iter().map(Cell::name).collect();
            assert_eq!(names.len(), cells(scale).len());
        }
    }
}
