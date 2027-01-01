// lane: proof-core
//! `card-year run` without a kill (`proof-design.md` §2.2, §2.3). With `--kill-seed` or `--kill-at`, step 1
//! is done here and `parent::kill_run` does the rest.

use super::args::{EpochSelection, KillChoice, RunArgs, WorldChoice};
use super::check::{io_error, not_followed};
use super::common::{code, hex, print};
use super::digest::{self, SummaryInput};
use super::epochs::{unrecorded_line, EpochLine, Epochs};
use super::predict::{self, Barrier, Prediction};
use super::probe::{evaluated_less, Probe, ProbeOptions};
use super::rundir::{self, DirOps, OsDir};
use super::{generate_cmd, image, parent, schedule, CommandEnd, ProofError};
use entries::{judge_kinds, judge_kinds_of_a_life, Opens};
use vouch::{exported, start_failed, vouch};
use crate::run::error::IMAGE_UNTAGGED;
use crate::run::{change, check_inputs, files, kind, lock_dir, stands_at_stop, start, Begun, EndValue, Expected, Options, Outcome, ResumePoint, Topology, Verdict};
use crate::wire::record;
use crate::world::{Derivation, Kind, Manifest};
use nanocrick::abi::status;
use nanocrick::{savepoint, NcError, RunReport, StopReason};
use std::io::{BufReader, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};

pub(crate) mod entries;
mod vouch;

/// `card-year run` in every form (§2, §2.2; PROOF-046 to PROOF-070).
// @spec NC-GYM-CARD-PROOF-002, NC-GYM-CARD-PROOF-004, NC-GYM-CARD-PROOF-005, NC-GYM-CARD-PROOF-017, NC-GYM-CARD-PROOF-019, NC-GYM-CARD-PROOF-020, NC-GYM-CARD-PROOF-046, NC-GYM-CARD-PROOF-047, NC-GYM-CARD-PROOF-529, NC-GYM-CARD-PROOF-530, NC-GYM-CARD-PROOF-540, NC-GYM-CARD-PROOF-572, NC-GYM-CARD-PROOF-740, NC-GYM-CARD-PROOF-980, NC-GYM-CARD-PROOF-981, NC-GYM-CARD-PROOF-991
pub fn run(args: &RunArgs, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    run_with(args, out, &mut OsDir)
}

/// [`run`] with the file operations outside the engine made through `ops`.
pub fn run_with(args: &RunArgs, out: &mut dyn Write, ops: &mut dyn DirOps) -> Result<CommandEnd, ProofError> {
    // The whole request, before a directory or a lock file exists.
    let options = args.options();
    options.validate()?;
    check_change(args)?;
    args.kill.as_ref().map_or(Ok(()), schedule::check)?;
    generate_cmd::validate(&args.world)?;
    check_partitions(args)?;
    let given = directory(args)?;
    let to_be_made = generate_cmd::makeable(&args.world, &given)?;
    if to_be_made {
        epochs_to_keep_exist(&args.world, args.keep_images.as_ref())?;
    }
    let images = args.keep_images.is_some() || args.check_invariants;
    judge_kinds(&given, Opens { results: !args.fresh, stream: to_be_made, images })?;
    let error = |e: std::io::Error| NcError::io(given.display(), e);
    std::fs::create_dir_all(&given).map_err(error)?;
    // Resolved once: a symbolic link turned from here on leads neither the locks nor the removals nor the results of
    // this command into another directory. `start` does the same with the path it is given (RUN-154).
    let dir = &given.canonicalize().map_err(error)?;
    let _lock = rundir::lock_command(dir)?;

    if !exists(&dir.join(files::MANIFEST))? {
        guard_stream(dir)?;
        super::cli::check_before_generating(args)?;
        generate_cmd::materialize(&args.world, dir)?;
    }
    let manifest = if args.fresh {
        start_over(dir, &options, &args.world, args.keep_images.as_ref(), ops)?
    } else {
        let manifest = check_inputs(dir, &options)?;
        check_choice(&args.world, &manifest)?;
        manifest
    };
    if args.kill.is_some() {
        return parent::command(args, dir, out);
    }
    let probe = ProbeOptions {
        pause_at: args.pause_at,
        keep_images: args.keep_images.clone(),
        check_invariants: args.check_invariants,
        ..ProbeOptions::default()
    };
    if let (Some(applied), Some(epoch)) = (args.apply_rules, args.stop_at_epoch) {
        let (resume, version_line, end) = first_part(dir, &manifest, &options, probe, ops)?;
        print(out, &(version_line.unwrap_or_default() + &digest::first_part(&manifest, resume.as_ref(), epoch, applied)))?;
        return Ok(end);
    }
    let begun = Begun::note(dir, &manifest)?;
    let finished = run_stream(dir, &manifest, &begun, &options, probe)?;
    write_results(dir, &begun, &options, finished, out, ops)
}

/// What cannot be asked together with a change of the rules version (§2, *The first part of a changed run*).
// @spec NC-GYM-CARD-PROOF-1246, NC-GYM-CARD-PROOF-692
pub(super) fn check_change(args: &RunArgs) -> Result<(), ProofError> {
    let usage = |why: String| Err(ProofError::usage(format!("run: {why}")));
    let flag = match (args.apply_rules, args.stop_at_epoch) {
        (None, None) if args.unchecked_change && args.kill.is_some() => return usage("--unchecked-change excludes a kill run, whose lives apply the version of the manifest".into()),
        (None, None) => return Ok(()),
        (Some(_), None) if !args.unchecked_change => return usage("--apply-rules needs --stop-at-epoch, the barrier up to which it holds".into()),
        (None, Some(_)) => return usage("--stop-at-epoch needs --apply-rules".into()),
        (Some(_), _) => "--apply-rules",
    };
    let excluded = [
        ("a kill run", args.kill.is_some()),
        ("--fresh", args.fresh),
        ("--keep-images", args.keep_images.is_some()),
        ("--pause-at", args.pause_at.is_some()),
    ];
    excluded.iter().find(|(_, given)| *given).map_or(Ok(()), |(other, _)| usage(format!("{flag} excludes {other}")))
}

/// Runs the first part of a changed run up to its barrier, or nothing when the run stands there already; then there is no
/// resume point. A part has no result, so neither `export.bin` nor `digest.txt` is written; its files are compared with
/// what it wrote as those of a whole run are.
// @spec NC-GYM-CARD-PROOF-1247, NC-GYM-CARD-PROOF-1248, NC-GYM-CARD-PROOF-1249, NC-GYM-CARD-PROOF-677, NC-GYM-CARD-RULES-SWITCH-053
fn first_part(dir: &Path, manifest: &Manifest, options: &Options, probe: ProbeOptions, ops: &mut dyn DirOps) -> Result<(Option<ResumePoint>, Option<String>, CommandEnd), ProofError> {
    guard_images(dir)?;
    if stands_at_stop(dir, options).map_err(explain)? {
        return Ok((None, None, CommandEnd::default()));
    }
    let begun = Begun::note(dir, manifest)?;
    let finished = run_stream(dir, manifest, &begun, options, probe)?;
    ops.stream_run(dir);
    vouch(dir, &begun, options, &finished, || Ok(image::newest(dir)?.map(|(_, image)| image.header)))?;
    Ok((Some(finished.outcome.resume), finished.version_line, finished.end))
}

fn directory(args: &RunArgs) -> Result<PathBuf, ProofError> {
    args.dir.clone().map_or_else(|| generate_cmd::default_dir(&args.world), Ok)
}

/// Refuses a partition, given for the run or in a plan, that does not split the operators of the rules version to be
/// applied: `Options::validate` does not know the version and accepts the operators of every one. The version is that of
/// the stream in the directory, or of the world whose stream would be made there, unless `--apply-rules` names the one
/// before it. A version that such a world does not admit is refused here too, so that no stream is made for it. A stop that
/// the stream does not allow is found only in the stream, and a new one is then left behind.
///
/// Only reads, and a manifest by `check_inputs` alone, which judges the partition of the run after the manifest and
/// before the stream. What else it refuses is left to its call under the lock, behind the checks that come first there.
// @spec NC-GYM-CARD-PROOF-530, NC-GYM-CARD-PROOF-711
pub(super) fn check_partitions(args: &RunArgs) -> Result<(), ProofError> {
    let plans = match &args.kill {
        Some(KillChoice::Plans(plans)) => plans.as_slice(),
        _ => &[],
    };
    let any_partition = args.topology.partition.is_some() || !plans.is_empty();
    if !any_partition && args.apply_rules.is_none() {
        return Ok(());
    }
    let options = args.options();
    let dir = directory(args)?;
    let version = if exists(&dir.join(files::MANIFEST))? {
        if !any_partition {
            return Ok(());
        }
        match check_inputs(&dir, &options) {
            Ok(manifest) => change::applied_version(manifest.rules_version(), &options)?,
            Err(e) if e.code == "NC-E-USAGE" => return Err(e.into()),
            Err(_) => return Ok(()),
        }
    } else {
        change::applied_version(generate_cmd::params(&args.world)?.rules.version(), &options)?
    };
    options.fits(version)?;
    plans.iter().try_for_each(|plan| {
        let options = Options { topology: plan.topology.to_topology(), ..Options::default() };
        options.fits(version).map_err(|e| ProofError::usage(format!("{plan}: {}", e.detail)))
    })
}

/// Whether a directory entry of this name exists, a dangling link included.
fn exists(path: &Path) -> Result<bool, ProofError> {
    Ok(kind::entry(path)?.is_some())
}

/// Refuses an epoch id to keep that a well-formed stream which has yet to be made will not have: over `D` days its
/// CHECKPOINTs are 1 to `D + 1` (§2; PROOF-981). The ids of a mutated stream are known only when it exists.
// @spec NC-GYM-CARD-PROOF-981
fn epochs_to_keep_exist(world: &WorldChoice, keep: Option<&EpochSelection>) -> Result<(), ProofError> {
    let mutated = matches!(world, WorldChoice::Fixture(name) if generate_cmd::fixture(name)?.mutations.is_some());
    let Some(selection) = keep.filter(|_| !mutated) else { return Ok(()) };
    let last = u64::from(generate_cmd::params(world)?.days()).wrapping_add(1);
    let barriers: Vec<Barrier> = (1..=last).map(|epoch_id| Barrier { position: 0, epoch_id }).collect();
    select_images(selection, &barriers).map(|_| ())
}

/// The line that names a topology other than the engine's default one, `-` for each value left to the engine.
// @spec NC-GYM-CARD-PROOF-811
pub fn topology_line(topology: &Topology) -> Option<String> {
    if *topology == Topology::default() {
        return None;
    }
    let value = |v: Option<usize>| v.map_or("-".to_owned(), |v| v.to_string());
    let partition = topology.partition.as_ref().map_or("-".to_owned(), |sizes| sizes.iter().map(usize::to_string).collect::<Vec<_>>().join(","));
    let verified = if topology.verify_ownership { "on" } else { "off" };
    Some(format!("topology   partition {partition}, batch {}, ring {}, ownership verification {verified}\n", value(topology.batch_size), value(topology.ring_capacity)))
}

/// Step 5 of §2.2: `export.bin`, the comparison of the files with what the run wrote, the printed text and `digest.txt`,
/// also when a check failed. Without a valid image it writes nothing; [`run_directory`] has counted that as a failed check.
// @spec NC-GYM-CARD-PROOF-034, NC-GYM-CARD-PROOF-035, NC-GYM-CARD-PROOF-426, NC-GYM-CARD-PROOF-982, NC-GYM-CARD-PROOF-988, NC-GYM-CARD-PROOF-992
fn write_results(dir: &Path, begun: &Begun, options: &Options, finished: Finished, out: &mut dyn Write, ops: &mut dyn DirOps) -> Result<CommandEnd, ProofError> {
    ops.stream_run(dir);
    let text = finished.summary.as_ref().map(|input| {
        savepoint::export(&dir.join(files::SAVEPOINT_BASE), &dir.join(rundir::EXPORT))?;
        digest::summary(dir, input)
    });
    ops.results_read(dir);
    // Before the error of a text that could not be made, which may only be the consequence of a change.
    vouch(dir, begun, options, &finished, || if matches!(text, Some(Ok(_))) { exported(dir) } else { Ok(None) })?;
    if let Some(text) = text.transpose()? {
        let (path, tmp) = (dir.join(rundir::DIGEST), dir.join(rundir::DIGEST_TMP));
        ops.write(&tmp, text.as_bytes()).map_err(|e| NcError::io(tmp.display(), e))?;
        ops.rename(&tmp, &path).map_err(|e| NcError::io(path.display(), e))?;
        // What describes this process alone is no part of `digest.txt`.
        print(out, &[topology_line(&finished.outcome.topology), finished.version_line].into_iter().flatten().chain([text]).collect::<String>())?;
    }
    Ok(finished.end)
}

/// What `start` is told to expect (§2.2, step 3; PROOF-050 to PROOF-053). `prediction` is needed unless the stream is well formed.
// @spec NC-GYM-CARD-PROOF-050, NC-GYM-CARD-PROOF-051, NC-GYM-CARD-PROOF-052, NC-GYM-CARD-PROOF-053
pub fn expected(manifest: &Manifest, prediction: Option<&Prediction>) -> Result<Expected, ProofError> {
    if manifest.derivation == Derivation::None {
        return Ok(Expected {
            last_epoch: Some(manifest.records.checkpoint),
            egress_records: Some(manifest.world.requests_expected_approved),
            dead_letters: Some(0),
        });
    }
    let prediction = prediction.ok_or_else(|| ProofError::new(70, "a stream that is not well formed is run without the oracle's prediction"))?;
    Ok(Expected {
        // Without an accepted CHECKPOINT there is no epoch id to expect; the run then fails for its missing image.
        last_epoch: promised_barriers(manifest).or(prediction.barriers.last().map(|b| b.epoch_id)),
        egress_records: Some(prediction.egress.len() as u64),
        dead_letters: Some(prediction.dead_letters.len() as u64),
    })
}

/// The barrier list (§1.1), and for a stream that is not well formed the oracle's prediction it comes from. In a
/// well-formed stream it is every CHECKPOINT.
fn barriers(dir: &Path, manifest: &Manifest) -> Result<(Vec<Barrier>, Option<Prediction>), ProofError> {
    let path = dir.join(files::INGRESS);
    if manifest.derivation != Derivation::None {
        let prediction = predict::predict(&mut predict::model(manifest)?, &path)?;
        return Ok((prediction.barriers.clone(), Some(prediction)));
    }
    let error = |e: std::io::Error| io_error(&path, &e);
    let mut ingress = BufReader::with_capacity(1 << 16, std::fs::File::open(&path).map_err(error)?);
    let mut list = Vec::new();
    let mut bytes = [0; 128];
    for position in 0.. {
        match ingress.read_exact(&mut bytes) {
            Ok(()) => {}
            Err(e) if e.kind() == ErrorKind::UnexpectedEof => break,
            Err(e) => return Err(error(e)),
        }
        let record = record::from_bytes(&bytes);
        if record.status_flag == status::CHECKPOINT {
            list.push(Barrier { position, epoch_id: record.sequence_id });
        }
    }
    Ok((list, None))
}

/// A run directory after `start` returned an outcome.
#[derive(Clone, Debug)]
pub struct Finished {
    /// What `start` returned.
    pub outcome: Outcome,
    /// The epochs the probe saw committed, in order.
    pub committed: Vec<EpochLine>,
    /// The newest of them, or the epoch the run resumed from when it committed none.
    pub last_commit: Option<EpochLine>,
    /// Epoch ids whose invariants were checked.
    pub checked: Vec<u64>,
    /// The line `version`, where the restored epoch was judged by the version of the manifest for want of a record.
    pub version_line: Option<String>,
    /// Every failed check of §2.2, steps 3 and 4, and every violated invariant.
    pub end: CommandEnd,
    /// What the text of §4 needs beside the files; `None` when no image is valid.
    pub summary: Option<SummaryInput>,
}

/// A life's run of a directory that holds its stream: the kinds of its files, steps 2 to 4 of §2.2, and the comparison
/// of the files with what the run wrote. It takes no `command.lock` and prints nothing (PROOF-018, PROOF-049, PROOF-989).
// @spec NC-GYM-CARD-PROOF-989
pub fn run_directory(dir: &Path, options: &Options, probe: ProbeOptions) -> Result<Finished, ProofError> {
    judge_kinds_of_a_life(dir, probe.keep_images.is_some() || probe.check_invariants)?;
    let manifest = check_inputs(dir, options)?;
    let begun = Begun::note(dir, &manifest)?;
    let finished = run_stream(dir, &manifest, &begun, options, probe)?;
    vouch(dir, &begun, options, &finished, || Ok(image::newest(dir)?.map(|(_, image)| image.header)))?;
    Ok(finished)
}

/// Steps 2 to 4 of §2.2 with the manifest that `check_inputs` returned: the guard, `start` with the probe, the checks.
/// `card-year run` and [`run_directory`] share it.
// @spec NC-GYM-CARD-PROOF-015, NC-GYM-CARD-PROOF-049, NC-GYM-CARD-PROOF-054, NC-GYM-CARD-PROOF-193, NC-GYM-CARD-PROOF-194, NC-GYM-CARD-PROOF-195, NC-GYM-CARD-PROOF-425, NC-GYM-CARD-PROOF-426, NC-GYM-CARD-PROOF-684, NC-GYM-CARD-PROOF-1316
fn run_stream(dir: &Path, manifest: &Manifest, begun: &Begun, options: &Options, probe: ProbeOptions) -> Result<Finished, ProofError> {
    guard_images(dir)?;
    let (barriers, prediction) = barriers(dir, manifest)?;
    let selected = probe.keep_images.as_ref().map(|selection| select_images(selection, &barriers)).transpose()?;
    // A run told to stop early meets none of the numbers of the whole stream (PROOF-544).
    // Nor does one that applies another version than the manifest's: they are those of the manifest's rules.
    // The runs that have to differ miss them as well, so no life with a record is held to them, whatever it applies.
    let partial = probe.life_record.is_some()
        || options.stop_at_epoch.is_some()
        || change::applied_version(manifest.rules_version(), options)? != manifest.rules_version();
    let expected = if partial { Expected::default() } else { expected(manifest, prediction.as_ref())? };
    let check_invariants = probe.check_invariants;

    let mut probe = Probe::new(dir, manifest, probe)?;
    let outcome = start(dir, options, &expected, &mut probe).map_err(|e| start_failed(dir, begun, e))?;
    probe.ended(&outcome.report);
    let observed = probe.observed();

    let newest = image::newest(dir)?;
    let epochs = Epochs::read(dir)?;
    let mut failed = verdict_failures(&outcome.verdict);
    failed.extend(check_findings(&Findings {
        barriers: &barriers,
        promised: promised_barriers(manifest),
        resume: outcome.resume,
        report: &outcome.report,
        committed: &observed.committed,
        export: newest.as_ref().map(|(_, image)| (image.header.egress_record_offset, image.header.dlq_record_offset)),
        sinks: (sink_records(&dir.join(files::EGRESS))?, sink_records(&dir.join(files::DLQ))?),
        epochs: &epochs,
    }));
    if newest.is_none() {
        failed.push("savepoint image after the run: required a valid one, found none; there is no digest".into());
    }
    // In the order of the epochs, so the first line names the first violating one.
    failed.extend(observed.violations.iter().map(ToString::to_string));

    let resume = outcome.resume;
    let mut unavailable = Vec::new();
    let all = barriers.len() as u64;
    let checked = check_invariants.then_some(observed.checked.len() as u64);
    if let Some(n) = checked.filter(|n| *n < all) {
        let applied = change::applied_version(manifest.rules_version(), options)?;
        let last = barriers.last().map_or(0, |barrier| barrier.epoch_id);
        let why = not_followed(applied).unwrap_or_else(|| match options.stop_at_epoch.filter(|stop| *stop < last) {
            Some(stop) if resume.resumed => format!("the run was told to stop at epoch {stop}, and an earlier run committed the epochs up to {}", resume.epoch),
            Some(stop) => format!("the run was told to stop at epoch {stop}"),
            None => "an earlier run committed the others".into(),
        });
        unavailable.push(format!("invariants were asked for at {all} epochs and checked at {n}; {why}"));
    }
    let kept = selected.map(|ids| (kept_images(dir, &ids), ids.len() as u64));
    if let Some((have, want)) = kept.filter(|(have, want)| have < want) {
        unavailable.push(format!("{want} images were asked for and {have} are kept; an earlier run committed the other epochs"));
    }
    Ok(Finished {
        summary: newest.map(|_| SummaryInput { barriers: all, resume: outcome.resume, checked, skipped: evaluated_less(&observed.checks), kept }),
        outcome,
        last_commit: observed.committed.last().or_else(|| epochs.epochs.iter().rfind(|line| line.epoch_id == resume.epoch)).cloned(),
        committed: observed.committed,
        checked: observed.checked,
        version_line: observed.unrecorded.map(|epoch| unrecorded_line(manifest.rules_version(), epoch)),
        end: CommandEnd { failed, unavailable },
    })
}

/// Complete records of a sink file.
fn sink_records(path: &Path) -> Result<u64, ProofError> {
    Ok(std::fs::metadata(path).map_err(|e| io_error(path, &e))?.len() / 128)
}

/// Refuses a directory without a manifest that holds a result of a run, with `CARD-E-STREAM-LOST` (§2.2, step 1;
/// PROOF-484, PROOF-984). A directory with a manifest passes, and so does an `epochs.tsv` without an `epoch` line.
// @spec NC-GYM-CARD-PROOF-484, NC-GYM-CARD-PROOF-984
pub fn guard_stream(dir: &Path) -> Result<(), ProofError> {
    if exists(&dir.join(files::MANIFEST))? {
        return Ok(());
    }
    let left = if let Some(result) = entries::first_result(dir)? {
        result
    } else if !Epochs::read(dir)?.epochs.is_empty() {
        "an epoch line in epochs.tsv"
    } else {
        return Ok(());
    };
    let why = format!("{}: it holds {left} and no {}, so the stream of that run is lost; a new stream belongs in another directory", dir.display(), files::MANIFEST);
    Err(ProofError::refusal(code::STREAM_LOST, why))
}

/// Whether a file of the savepoint pair exists, valid or not.
fn has_images(dir: &Path) -> Result<bool, ProofError> {
    Ok(exists(&dir.join(files::IMAGE_A))? || exists(&dir.join(files::IMAGE_B))?)
}

/// The guard of §2.2, step 2: refuses an `epochs.tsv` that does not begin with `format 1`, with
/// `CARD-E-EVIDENCE`, and one with an `epoch` line beside no savepoint image, with `CARD-E-IMAGES-LOST`
/// (PROOF-023, PROOF-055, PROOF-056). Changes nothing.
// @spec NC-GYM-CARD-PROOF-023, NC-GYM-CARD-PROOF-055, NC-GYM-CARD-PROOF-056, NC-GYM-CARD-PROOF-065
pub fn guard_images(dir: &Path) -> Result<(), ProofError> {
    let epochs = Epochs::read(dir)?;
    match epochs.epochs.last() {
        Some(last) if !has_images(dir)? => Err(ProofError::refusal(
            code::IMAGES_LOST,
            format!(
                "{}: epochs.tsv records epoch {} as committed, and neither sp.a nor sp.b exists; put the images back, or start over with `card-year run --fresh`",
                dir.display(),
                last.epoch_id
            ),
        )),
        _ => Ok(()),
    }
}

/// Whether the flags ask for the stream of the manifest: rules version, parameters, kind and mutation lines. Otherwise
/// `CARD-E-STREAM-DIFFERS` (§2.2, step 1; PROOF-047, PROOF-048).
// @spec NC-GYM-CARD-PROOF-047, NC-GYM-CARD-PROOF-048, NC-GYM-CARD-PROOF-646
pub fn check_choice(world: &WorldChoice, manifest: &Manifest) -> Result<(), ProofError> {
    let (params, mutations) = match world {
        WorldChoice::Unspecified => return Ok(()),
        WorldChoice::Params { params, .. } => (params.clone(), None),
        WorldChoice::Fixture(name) => {
            let fixture = generate_cmd::fixture(name)?;
            (fixture.params, fixture.mutations)
        }
    };
    let differ = if params.rules.version() != manifest.rules_version() {
        "rules versions"
    } else if params != manifest.params {
        "parameters"
    } else {
        match (&mutations, &manifest.derivation) {
            (None, Derivation::None) => return Ok(()),
            (Some(asked), Derivation::Mutated { request, .. }) if asked.lines()? == request.lines()? => return Ok(()),
            (Some(_), Derivation::Mutated { .. }) => "mutations",
            _ => "kinds",
        }
    };
    Err(ProofError::refusal(code::STREAM_DIFFERS, format!("the flags ask for another stream than the one in the directory: their {differ} differ")))
}

/// `--fresh` up to the call of `start`: `lock_dir`, `check_inputs`, [`check_choice`], the epochs to keep, the
/// removals and the sync under the `DirLock`, which is dropped on return (§2.3; PROOF-058 to PROOF-060, PROOF-422,
/// PROOF-429 to PROOF-431, PROOF-541).
// @spec NC-GYM-CARD-PROOF-019, NC-GYM-CARD-PROOF-058, NC-GYM-CARD-PROOF-061, NC-GYM-CARD-PROOF-062, NC-GYM-CARD-PROOF-422, NC-GYM-CARD-PROOF-429, NC-GYM-CARD-PROOF-430, NC-GYM-CARD-PROOF-431, NC-GYM-CARD-PROOF-541
pub fn start_over(dir: &Path, options: &Options, world: &WorldChoice, keep: Option<&EpochSelection>, ops: &mut dyn DirOps) -> Result<Manifest, ProofError> {
    let _lock = lock_dir(dir)?;
    let manifest = check_inputs(dir, options)?;
    check_choice(world, &manifest)?;
    if let Some(selection) = keep {
        select_images(selection, &barriers(dir, &manifest)?.0)?;
    }
    crate::limits::check_limits(manifest.params.slot_count(), &options.topology)?;
    rundir::remove_results_with(dir, ops)?;
    Ok(manifest)
}

/// The number of barriers a manifest promises: its `records_checkpoint` for a well-formed stream and for one
/// edited with the counts of a well-formed base, else `None` (§2.2; PROOF-051, PROOF-052, PROOF-067).
pub fn promised_barriers(manifest: &Manifest) -> Option<u64> {
    let checkpoint = manifest.records.checkpoint;
    let kept_by_the_edit = manifest.base_kind() == Some(Kind::WellFormed) && checkpoint == u64::from(manifest.params.days()).wrapping_add(1);
    (manifest.derivation == Derivation::None || kept_by_the_edit).then_some(checkpoint)
}

/// An error of `start` as `run` reports it: unchanged, but for `CARD-E-IMAGE-UNTAGGED`, whose message also names
/// `card-year run --fresh` (§2.3; PROOF-057).
// @spec NC-GYM-CARD-PROOF-057
pub fn explain(error: NcError) -> ProofError {
    let mut error = ProofError::from(error);
    if error.code == Some(IMAGE_UNTAGGED) {
        error.message += "; `card-year run --fresh` removes the results of the directory and starts over";
    }
    error
}

/// The failed end checks of a verdict, one text each with the value required and the value found (PROOF-054, PROOF-421).
// The names of the checks are read by the attacks on the engine; they are the variants of `EndCheck`.
// @spec NC-GYM-CARD-PROOF-054
pub fn verdict_failures(verdict: &Verdict) -> Vec<String> {
    let Verdict::Fail(failed) = verdict else { return Vec::new() };
    let value = |v: EndValue| match v {
        EndValue::Number(n) => n.to_string(),
        EndValue::Stop(reason) => format!("{reason:?}"),
        EndValue::NoImage => "no image".to_owned(),
    };
    failed.iter().map(|f| format!("{:?}: required {}, found {}", f.check, value(f.required), value(f.found))).collect()
}

/// The epoch ids `--keep-images` selects, ascending; 64 for one that is not in the barrier list (PROOF-030, PROOF-031, PROOF-422).
// @spec NC-GYM-CARD-PROOF-030, NC-GYM-CARD-PROOF-031, NC-GYM-CARD-PROOF-422
pub fn select_images(selection: &EpochSelection, barriers: &[Barrier]) -> Result<Vec<u64>, ProofError> {
    let all: std::collections::BTreeSet<u64> = barriers.iter().map(|b| b.epoch_id).collect();
    let selected = match selection {
        EpochSelection::All => all,
        EpochSelection::Last => all.last().copied().into_iter().collect(),
        EpochSelection::Ids(ids) => {
            if let Some(unknown) = ids.iter().find(|id| !all.contains(id)) {
                return Err(ProofError::usage(format!("--keep-images: {unknown} is no epoch of the stream")));
            }
            ids.iter().copied().collect()
        }
    };
    Ok(selected.into_iter().collect())
}

/// How many of the selected epochs have a file in `images/` (PROOF-424, PROOF-425).
// @spec NC-GYM-CARD-PROOF-424
pub fn kept_images(dir: &Path, selected: &[u64]) -> u64 {
    selected.iter().filter(|&&id| rundir::image_path(dir, id).is_file()).count() as u64
}

/// What the checks of §2.2, step 4, compare.
#[derive(Clone, Debug)]
pub struct Findings<'a> {
    /// The barrier list.
    pub barriers: &'a [Barrier],
    /// [`promised_barriers`] of the manifest.
    pub promised: Option<u64>,
    /// Where the run began.
    pub resume: ResumePoint,
    /// The engine's report.
    pub report: &'a RunReport,
    /// The epochs the probe saw committed, in order.
    pub committed: &'a [EpochLine],
    /// Egress and DLQ record offsets of the export header; `None` when no image is valid.
    pub export: Option<(u64, u64)>,
    /// Records in the egress and DLQ files.
    pub sinks: (u64, u64),
    /// `epochs.tsv` after the run.
    pub epochs: &'a Epochs,
}

/// The checks of §2.2, step 4: one text for each that failed (PROOF-066 to PROOF-070).
// @spec NC-GYM-CARD-PROOF-066, NC-GYM-CARD-PROOF-067, NC-GYM-CARD-PROOF-068, NC-GYM-CARD-PROOF-069, NC-GYM-CARD-PROOF-070
pub fn check_findings(findings: &Findings) -> Vec<String> {
    let mut failed = Vec::new();
    failed.extend(wrong_commits(findings));
    let found = findings.barriers.len() as u64;
    if let Some(promised) = findings.promised.filter(|n| *n != found) {
        failed.push(format!("barrier list: required {promised} entries by the manifest, found {found}"));
    }
    let r = findings.report;
    let fates = [r.records_out, r.records_dlq, r.records_dropped, r.records_control].into_iter().fold(0u64, u64::wrapping_add);
    if r.records_in != fates {
        failed.push(format!("records_in: required {fates}, the sum of records_out, records_dlq, records_dropped and records_control, found {}", r.records_in));
    }
    if let Some((egress, dlq)) = findings.export {
        for (sink, required, found) in [(files::EGRESS, egress, findings.sinks.0), (files::DLQ, dlq, findings.sinks.1)] {
            if required != found {
                failed.push(format!("records in {sink}: required {required} by the export's header, found {found}"));
            }
        }
    }
    failed.extend(disagreeing_lines(findings.epochs));
    failed
}

/// The first place at which the epochs committed are not the barriers after the resume point, up to the epoch
/// the run was told to stop at.
fn wrong_commits(findings: &Findings) -> Option<String> {
    let first = findings.resume.first_record;
    let last = match findings.report.stop {
        StopReason::StopAtEpoch(epoch) => epoch,
        _ => u64::MAX,
    };
    let required: Vec<u64> = findings.barriers.iter().filter(|b| b.position >= first && b.epoch_id <= last).map(|b| b.epoch_id).collect();
    let found: Vec<u64> = findings.committed.iter().map(|line| line.epoch_id).collect();
    let at = (0..required.len().max(found.len())).find(|&i| required.get(i) != found.get(i))?;
    let name = |epoch: Option<&u64>| epoch.map_or("none".to_owned(), |id| format!("epoch {id}"));
    Some(format!(
        "epochs committed after record {first}: required {} in all, found {}; at number {}: required {}, found {}",
        required.len(),
        found.len(),
        at.wrapping_add(1),
        name(required.get(at)),
        name(found.get(at))
    ))
}

/// A text for every `epoch` line that differs from the first line of its epoch in more than the mark and the life.
fn disagreeing_lines(epochs: &Epochs) -> Vec<String> {
    let mut first = std::collections::BTreeMap::new();
    let mut failed = Vec::new();
    for line in &epochs.epochs {
        let known: &EpochLine = first.entry(line.epoch_id).or_insert(line);
        if known.same_epoch_state(line) {
            continue;
        }
        let numbers = [("ingress offset", known.ingress, line.ingress), ("egress offset", known.egress, line.egress), ("DLQ offset", known.dlq, line.dlq)];
        let (field, required, found) = match numbers.into_iter().find(|(_, a, b)| a != b) {
            Some((field, a, b)) => (field, a.to_string(), b.to_string()),
            None if known.state_root != line.state_root => ("state_root", hex(&known.state_root), hex(&line.state_root)),
            None => ("header", hex(&known.header), hex(&line.header)),
        };
        failed.push(format!("epochs.tsv, epoch {} of life {}: {field} required {required} as in life {}, found {found}", line.epoch_id, line.life, known.life));
    }
    failed
}
