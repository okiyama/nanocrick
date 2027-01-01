// lane: proof-matrix
//! The suite `determinism` (`proof-design.md` §11.1).

use super::attack_cmd::failed_case;
use super::epochs::Epochs;
use super::fixtures::{fixture, hash_of_hex, make, read, Fixture, Stream};
use super::rundir::{link_stream, seeded_kill_dir, KILLS};
use super::{pool, scale, ProofError, Scale, Suite, SuiteContext, SuiteReport};
use crate::run::files::{INGRESS, MANIFEST};
use crate::world::{generate, WorldParams};
use super::rundir::process::run_limited;
use nc_conformance::cell::{one_line, time_limit};
use std::path::{Path, PathBuf};
use std::process::Command;

/// The two files of a generated stream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamFiles {
    /// `ingress.bin`.
    pub ingress: Vec<u8>,
    /// `ingress.manifest`.
    pub manifest: Vec<u8>,
}

/// What one process left.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProcessRun {
    /// The digest.
    pub digest: [u8; 32],
    /// `epochs.tsv`.
    pub epochs: Epochs,
}

/// The streams run in two processes at a scale (PROOF-239 to PROOF-241, PROOF-617, PROOF-1092, PROOF-1229).
// @spec NC-GYM-CARD-PROOF-239, NC-GYM-CARD-PROOF-240, NC-GYM-CARD-PROOF-241, NC-GYM-CARD-PROOF-617, NC-GYM-CARD-PROOF-1092, NC-GYM-CARD-PROOF-1229, NC-GYM-CARD-PROOF-1269
pub fn streams(scale: Scale) -> Vec<&'static str> {
    let mut streams = vec!["short", "hostile-short", "payments"];
    if scale >= Scale::Release {
        streams.extend(["golden", "fees", "expiry", "limits"]);
    }
    if scale >= Scale::Long {
        streams.push("slice");
    }
    streams
}

/// Whether two byte strings are equal; the error gives the first difference.
fn same_bytes(what: &str, first: &[u8], second: &[u8]) -> Result<(), String> {
    if first == second {
        return Ok(());
    }
    let at = first.iter().zip(second).take_while(|(a, b)| a == b).count();
    Err(format!("{what} differs from byte {at} on (lengths {} and {})", first.len(), second.len()))
}

/// Whether one set of parameters gave the same two files twice; the error names the file and the first byte that differs (PROOF-237).
// @spec NC-GYM-CARD-PROOF-237
pub fn same_stream(first: &StreamFiles, second: &StreamFiles) -> Result<(), String> {
    same_bytes(INGRESS, &first.ingress, &second.ingress)?;
    same_bytes(MANIFEST, &first.manifest, &second.manifest)
}

/// Whether two seeds gave different ingress files; a different manifest is not enough (PROOF-238).
// @spec NC-GYM-CARD-PROOF-238
pub fn different_ingress(first: &StreamFiles, second: &StreamFiles) -> Result<(), String> {
    if first.ingress == second.ingress {
        return Err(format!("two seeds gave the same {INGRESS}"));
    }
    Ok(())
}

/// Whether two processes left the same digest and the same `epoch` lines apart from the life (PROOF-239).
// @spec NC-GYM-CARD-PROOF-239
pub fn same_run(first: &ProcessRun, second: &ProcessRun) -> Result<(), String> {
    if first.digest != second.digest {
        return Err("the digests differ".to_owned());
    }
    same_epochs(&first.epochs, &second.epochs)
}

/// Whether two runs left the same `epoch` lines apart from the life, at least one.
// @spec NC-GYM-CARD-PROOF-239, NC-GYM-CARD-PROOF-813
pub(super) fn same_epochs(first: &Epochs, second: &Epochs) -> Result<(), String> {
    let (a, b) = (&first.epochs, &second.epochs);
    if a.is_empty() || a.len() != b.len() {
        return Err(format!("{} and {} epoch lines; both need the same number, at least 1", a.len(), b.len()));
    }
    for (i, (x, y)) in a.iter().zip(b).enumerate() {
        // Every field but the life, the mark included.
        let mut y = y.clone();
        y.life = x.life;
        if *x != y {
            return Err(format!("epoch line {i} differs: epoch {} at record {} and epoch {} at record {}", x.epoch_id, x.ingress, y.epoch_id, y.ingress));
        }
    }
    Ok(())
}

/// Whether two runs of one schedule gave byte-identical kill lists; two empty ones prove nothing and fail (PROOF-478).
// @spec NC-GYM-CARD-PROOF-478
pub fn same_kill_list(first: &[u8], second: &[u8]) -> Result<(), String> {
    if first.is_empty() {
        return Err("the kill list is empty".to_owned());
    }
    same_bytes("the kill list", first, second)
}

/// Runs `card-year run --dir DIR` with further arguments and returns the digest it printed last. An exit
/// code other than 0 and a missing digest line are errors.
pub(super) fn run_command(binary: &Path, dir: &Path, further: &[String]) -> Result<[u8; 32], String> {
    run_and_read(binary, dir, further).map(|(digest, _)| digest)
}

/// [`run_command`] with everything the command printed to stdout.
pub(super) fn run_and_read(binary: &Path, dir: &Path, further: &[String]) -> Result<([u8; 32], String), String> {
    let mut command = Command::new(binary);
    command.arg("run").arg("--dir").arg(dir).args(further);
    let finished = run_limited(&mut command, Some(time_limit()?))?;
    if finished.status.code() != Some(0) {
        return Err(format!("{:?} ended with {}: {}", command, finished.status, one_line(&finished.stderr)));
    }
    let stdout = String::from_utf8_lossy(&finished.stdout).into_owned();
    let digest = stdout.lines().last().and_then(|line| line.strip_prefix("digest")).and_then(|hex| hash_of_hex(hex.trim_start().as_bytes()));
    let digest = digest.ok_or_else(|| format!("{command:?} printed no digest as its last line"))?;
    Ok((digest, stdout))
}

/// An empty directory below the suite's scratch.
pub(super) fn empty_dir(scratch: &Path, name: &str) -> Result<PathBuf, ProofError> {
    let dir = scratch.join(name);
    let failed = |e: std::io::Error| ProofError::new(74, format!("{}: {e}", dir.display()));
    match std::fs::remove_dir_all(&dir) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(failed(e)),
        _ => {}
    }
    std::fs::create_dir_all(&dir).map_err(failed)?;
    Ok(dir)
}

/// A fixture the suite needs by name.
fn needed(name: &str) -> Result<Fixture, ProofError> {
    fixture(name).ok_or_else(|| ProofError::new(70, format!("no fixture is named {name:?}")))
}

fn generated(params: &WorldParams, scratch: &Path, name: &str) -> Result<StreamFiles, ProofError> {
    let dir = empty_dir(scratch, name)?;
    generate(params, &dir)?;
    Stream::files(&dir)
}

/// One stream in two directories, the second a link to the first.
fn twice(name: &str, scratch: &Path, prefix: &str) -> Result<[PathBuf; 2], ProofError> {
    let first = empty_dir(scratch, &format!("{prefix}-{name}-1"))?;
    let second = empty_dir(scratch, &format!("{prefix}-{name}-2"))?;
    make(&needed(name)?, &first)?;
    link_stream(&first, &second)?;
    Ok([first, second])
}

/// The seed of the schedule that is run twice.
const KILL_SEED: u64 = 1;

/// The case that runs three stages, one thread each; the other runs have the default topology (PROOF-861).
const STAGED: &str = "runs-agree:hostile-short:1,1,1";

/// One case by its id: `stream-repeats`, `seeds-differ`, `runs-agree:<stream>`, `runs-agree:<stream>:<partition>` or
/// `kill-lists-agree`.
fn case(id: &str, context: &SuiteContext) -> Result<Result<(), String>, ProofError> {
    let scratch = &context.scratch;
    match id {
        "stream-repeats" => {
            let params = needed("short")?.params;
            Ok(same_stream(&generated(&params, scratch, "repeat-1")?, &generated(&params, scratch, "repeat-2")?))
        }
        "seeds-differ" => {
            let params = needed("short")?.params;
            let other = WorldParams { seed: params.seed ^ 1, ..params.clone() };
            Ok(different_ingress(&generated(&params, scratch, "seed-1")?, &generated(&other, scratch, "seed-2")?))
        }
        "kill-lists-agree" => {
            let kills = scale::constants(Scale::Fast).kills_per_run;
            let flags = ["--kill-seed".to_owned(), KILL_SEED.to_string(), "--kills".to_owned(), kills.to_string()];
            let mut lists = Vec::new();
            for dir in twice("hostile-short", scratch, "kills")? {
                if let Err(e) = run_command(&context.binary, &dir, &flags) {
                    return Ok(Err(e));
                }
                lists.push(read(&seeded_kill_dir(&dir, KILL_SEED, kills).join(KILLS))?);
            }
            Ok(same_kill_list(&lists[0], &lists[1]))
        }
        _ => {
            let name = id.strip_prefix("runs-agree:").ok_or_else(|| ProofError::usage(format!("determinism has no case {id:?}")))?;
            let (name, flags, prefix) = match name.split_once(':') {
                Some((name, partition)) => (name, vec!["--partition".to_owned(), partition.to_owned()], "staged-runs"),
                None => (name, vec![], "runs"),
            };
            let mut runs = Vec::new();
            for dir in twice(name, scratch, prefix)? {
                match run_command(&context.binary, &dir, &flags) {
                    Ok(digest) => runs.push(ProcessRun { digest, epochs: Epochs::read(&dir)? }),
                    Err(e) => return Ok(Err(e)),
                }
            }
            Ok(same_run(&runs[0], &runs[1]))
        }
    }
}

/// `attack determinism` (PROOF-237 to PROOF-241, PROOF-478). Its assertions are `stream-repeats`,
/// `seeds-differ`, `runs-agree` and `kill-lists-agree`. The source scan is a test of [`super::scan`].
// @spec NC-GYM-CARD-PROOF-237, NC-GYM-CARD-PROOF-238, NC-GYM-CARD-PROOF-239, NC-GYM-CARD-PROOF-240, NC-GYM-CARD-PROOF-241, NC-GYM-CARD-PROOF-413, NC-GYM-CARD-PROOF-478, NC-GYM-CARD-PROOF-524, NC-GYM-CARD-PROOF-861
pub fn determinism(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    let mut report = SuiteReport::new(Suite::Determinism, context.scale);
    report.single_case = context.case.is_some();
    let mut ids = vec!["stream-repeats".to_owned(), "seeds-differ".to_owned(), "kill-lists-agree".to_owned()];
    ids.extend(streams(context.scale).iter().map(|s| format!("runs-agree:{s}")));
    ids.push(STAGED.to_owned());
    if let Some(wanted) = &context.case {
        ids.retain(|id| id == wanted);
        if ids.is_empty() {
            return Err(ProofError::usage(format!("determinism has no case {wanted:?} at scale {}", context.scale.name())));
        }
    }
    let assertion = |id: &str| id.split(':').next().unwrap_or_default().to_owned();
    if context.case.is_none() {
        for id in &ids {
            let cases = ids.iter().filter(|other| assertion(other) == assertion(id)).count();
            report.floor(&assertion(id), cases as u64);
        }
    }
    for (id, ended) in pool::run_cases(ids.iter().collect(), |id: &String| (id, pool::guarded(|| case(id, context)))) {
        let result = match ended {
            Ok(result) => result,
            Err(e) => {
                failed_case(&mut report, id, &e);
                continue;
            }
        };
        if result.is_ok() {
            report.cases_passed += 1;
        } else {
            report.cases_failed += 1;
        }
        let command = format!("card-year attack determinism --scale {} --case {id}", context.scale.name());
        report.assert(&assertion(id), result.is_ok(), || format!("{id}: {}; {command}", result.err().unwrap_or_default()));
    }
    Ok(report)
}
