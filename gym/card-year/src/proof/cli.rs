// lane: proof-core
//! Argument parsing by hand, and dispatch (`proof-design.md` §2).

use super::args::{
    AttackArgs, CheckArgs, Command, CompareArgs, EpochSelection, GenerateArgs, ImageSource, KillChoice, MeasureArgs, MeasuredWorld, MutateArgs, ReportArgs,
    ReportKind, RunArgs, WorldChoice,
};
use super::common::{decimal, print, unhex};
use super::plan::Plan;
use super::{generate_cmd, schedule, CommandEnd, ProofError, Scale, Suite};
use crate::limits::{check_limits, check_standard_output};
use crate::run::Topology;
use crate::world::{MutationRequest, WorldParams, HOLD_SETTINGS, LATE_FEE_SETTINGS, LIMIT_SETTINGS, PAYMENT_SETTINGS};
use std::io::Write;
use std::path::PathBuf;

const USAGE: &str = "\
usage:
  card-year generate [WORLD] [--dir DIR]
  card-year mutate --from DIR --dir DIR --mutation KIND:COUNT ... --mutation-seed SEED
  card-year check-stream DIR
  card-year run [WORLD] [--dir DIR] [TOPOLOGY] [--check-invariants] [--keep-images all|LIST] [--fresh]
  card-year run [WORLD] [--dir DIR] [--check-invariants] --kill-seed K [--kills M]
  card-year run [WORLD] [--dir DIR] [--check-invariants] --kill-at PLAN ...
  card-year run [--dir DIR] [TOPOLOGY] --apply-rules 4 --stop-at-epoch ID
  card-year export DIR [--epoch ID] [--out FILE]
  card-year report statements|decisions (DIR | IMAGE --manifest FILE) [--account A]
  card-year report summary (DIR | IMAGE --manifest FILE)
  card-year check (DIR [--epoch ID] | IMAGE --manifest FILE) [--previous IMAGE]
  card-year compare DIR [--epochs last|all|LIST]
  card-year attack SUITE ... [--scale fast|release|long] [--record] [--case ID]
  card-year attack matrix --write-golden
  card-year measure --results FILE [--world slice|year] [--lock FILE] [--max-load L] [--wait S] [--runs R]

  DIR       a run directory; generate and run default to target/card-year/<name>-<digits>
  WORLD     --world slice|year|payments|fees|expiry|limits, --rules-version 1|2|3|4|5 and any parameter below,
            or --fixture NAME; default slice, at the rules version of the set
  TOPOLOGY  --partition A,B,...  --batch N  --ring N  --verify-ownership
  ID        an epoch id; without it export and check take the last state the run recorded, or refuse
  LIST      epoch ids separated by commas
  SEED      16 lowercase hexadecimal digits without a prefix, as a manifest writes them
  K, M      decimal numbers; M is 25 when it is not given
  SUITE     kills, barriers, sim, power, errors, matrix, invariants, oracle, change, determinism,
            engine, external, mutants, or all, which is every suite but external and mutants

  --fresh   removes the results of earlier runs of the directory, once every check has passed
  --apply-rules, --stop-at-epoch
            run a stream of rules version 5 with the rules of version 4 up to that barrier, which must come
            before the first request limit; the next run without the two applies version 5 from there on
  --unchecked-change
            lets --apply-rules 4 pass a request limit or run to the end, for comparisons of changed runs

world parameters, each with a value as a manifest writes it (--seed takes a SEED); the last sixteen are
seven payment settings, which need rules version 2 or higher, two late fee amounts, which need version 3
or higher, the term of a hold and the share of purchases never cleared, which need version 4 or higher,
and five settings of the request limits, which need version 5:
";

/// The usage text. It names neither `life`, `timed-life` nor `--pause-at` (PROOF-013).
// @spec NC-GYM-CARD-PROOF-013
pub fn usage() -> String {
    USAGE.to_owned() + &parameters().map(|(_, flag)| format!("  {flag}\n")).collect::<String>()
}

/// Every world parameter, those that only a higher rules version has included: its name in a manifest and its flag, in the
/// order of the manifest's lines.
fn parameters() -> impl Iterator<Item = (String, String)> {
    let lines = WorldParams::slice().lines();
    let names: Vec<String> = lines.lines().filter_map(|line| Some(line.split_once(" = ")?.0.to_owned())).collect();
    let of_a_version = PAYMENT_SETTINGS.into_iter().chain(LATE_FEE_SETTINGS).chain(HOLD_SETTINGS).chain(LIMIT_SETTINGS).map(str::to_owned);
    names.into_iter().chain(of_a_version).map(|name| (name.clone(), format!("--{}", name.replace('_', "-"))))
}

/// The arguments after the command's name, read from left to right.
struct Reader<'a>(std::slice::Iter<'a, String>);

impl<'a> Reader<'a> {
    fn next(&mut self) -> Option<&'a str> {
        self.0.next().map(String::as_str)
    }
    /// The value of a flag: the next argument, which is neither empty nor a flag itself.
    fn value(&mut self, flag: &str) -> Result<&'a str, ProofError> {
        match self.next() {
            Some(value) if !value.is_empty() && !value.starts_with("--") => Ok(value),
            Some(value) => Err(ProofError::usage(format!("{flag} needs a value, not {value:?}"))),
            None => Err(ProofError::usage(format!("{flag} needs a value"))),
        }
    }
}

/// Sets what may be given once.
fn once<T>(slot: &mut Option<T>, flag: &str, value: T) -> Result<(), ProofError> {
    match slot.replace(value) {
        None => Ok(()),
        Some(_) => Err(ProofError::usage(format!("{flag} is given twice"))),
    }
}

fn required<T>(slot: Option<T>, what: &str) -> Result<T, ProofError> {
    slot.ok_or_else(|| ProofError::usage(format!("{what} is missing")))
}

/// Refuses an argument the command does not have.
fn unexpected<T>(command: &str, argument: &str) -> Result<T, ProofError> {
    let what = if argument.starts_with('-') { "flag" } else { "argument" };
    Err(ProofError::usage(format!("{command}: unexpected {what} {argument:?}")))
}

fn number<T: std::str::FromStr>(flag: &str, text: &str) -> Result<T, ProofError> {
    decimal(text).ok_or_else(|| ProofError::usage(format!("{flag}: {text:?} is no number it takes")))
}

/// Decimal numbers separated by commas.
fn numbers<T: std::str::FromStr>(flag: &str, text: &str) -> Result<Vec<T>, ProofError> {
    text.split(',').map(|n| number(flag, n)).collect()
}

/// `all`, or a list of epoch ids.
fn epochs(flag: &str, text: &str) -> Result<EpochSelection, ProofError> {
    match text {
        "all" => Ok(EpochSelection::All),
        list => Ok(EpochSelection::Ids(numbers(flag, list)?)),
    }
}

/// A seed as a manifest writes it.
fn seed(flag: &str, text: &str) -> Result<u64, ProofError> {
    let bytes: Option<[u8; 8]> = unhex(text).and_then(|bytes| bytes.try_into().ok());
    bytes.map(u64::from_be_bytes).ok_or_else(|| ProofError::usage(format!("{flag}: {text:?} is not 16 lowercase hexadecimal digits")))
}

/// The one path a command takes without a flag.
fn positional(command: &str, argument: &str, path: &mut Option<PathBuf>) -> Result<(), ProofError> {
    if argument.is_empty() || argument.starts_with('-') || path.is_some() {
        return unexpected(command, argument);
    }
    *path = Some(argument.into());
    Ok(())
}

/// The flags of `WORLD`, as far as they were read.
#[derive(Default)]
struct WorldFlags {
    world: Option<String>,
    fixture: Option<String>,
    rules_version: Option<u32>,
    parameters: Vec<(String, String)>,
}

impl WorldFlags {
    /// Reads the flag if it is one of `WORLD`; `false` when it is not.
    fn read(&mut self, flag: &str, rest: &mut Reader) -> Result<bool, ProofError> {
        match flag {
            "--world" => once(&mut self.world, flag, rest.value(flag)?.to_owned())?,
            "--fixture" => once(&mut self.fixture, flag, rest.value(flag)?.to_owned())?,
            "--rules-version" => {
                let version = match rest.value(flag)? {
                    "1" => 1,
                    "2" => 2,
                    "3" => 3,
                    "4" => 4,
                    "5" => 5,
                    other => return Err(ProofError::usage(format!("{flag}: {other:?} is none of 1, 2, 3, 4 and 5"))),
                };
                once(&mut self.rules_version, flag, version)?;
            }
            _ => {
                let Some((name, _)) = parameters().find(|(_, known)| known == flag) else { return Ok(false) };
                if self.parameters.iter().any(|(given, _)| *given == name) {
                    return Err(ProofError::usage(format!("{flag} is given twice")));
                }
                self.parameters.push((name, rest.value(flag)?.to_owned()));
            }
        }
        Ok(true)
    }
    /// The choice. The named set is the start and the rules version comes next, wherever they stand on the line: a setting
    /// that this version does not have is refused here (PROOF-648, PROOF-654, PROOF-1050, PROOF-1192, PROOF-1238).
    // @spec NC-GYM-CARD-PROOF-575, NC-GYM-CARD-PROOF-576, NC-GYM-CARD-PROOF-577, NC-GYM-CARD-PROOF-647, NC-GYM-CARD-PROOF-648, NC-GYM-CARD-PROOF-654
    // @spec NC-GYM-CARD-PROOF-1050, NC-GYM-CARD-PROOF-1051, NC-GYM-CARD-PROOF-1191, NC-GYM-CARD-PROOF-1192, NC-GYM-CARD-PROOF-1193, NC-GYM-CARD-PROOF-1237, NC-GYM-CARD-PROOF-1238, NC-GYM-CARD-PROOF-1239
    fn choice(self) -> Result<WorldChoice, ProofError> {
        if let Some(name) = self.fixture {
            if self.world.is_some() || self.rules_version.is_some() || !self.parameters.is_empty() {
                return Err(ProofError::usage("--fixture names a whole stream; it excludes --world, --rules-version and the world parameters"));
            }
            generate_cmd::fixture(&name)?;
            return Ok(WorldChoice::Fixture(name));
        }
        if self.world.is_none() && self.rules_version.is_none() && self.parameters.is_empty() {
            return Ok(WorldChoice::Unspecified);
        }
        let name = self.world.unwrap_or_else(|| "slice".to_owned());
        let mut params = match &*name {
            "slice" => WorldParams::slice(),
            "year" => WorldParams::year(),
            "payments" => WorldParams::payments(),
            "fees" => WorldParams::fees(),
            "expiry" => WorldParams::expiry(),
            "limits" => WorldParams::limits(),
            _ => return Err(ProofError::usage(format!("--world: {name:?} is not slice, year, payments, fees, expiry or limits"))),
        };
        if let Some(version) = self.rules_version {
            params.set_rules_version(version)?;
        }
        for (parameter, value) in &self.parameters {
            params.set(parameter, value)?;
        }
        Ok(WorldChoice::Params { name, params })
    }
}

/// Parses the arguments after the program name. Touches no file; every refusal is a usage error (§2; PROOF-001,
/// PROOF-002, PROOF-064).
// @spec NC-GYM-CARD-PROOF-001, NC-GYM-CARD-PROOF-002, NC-GYM-CARD-PROOF-064, NC-GYM-CARD-PROOF-567, NC-GYM-CARD-PROOF-568
// @spec NC-GYM-CARD-PROOF-569, NC-GYM-CARD-PROOF-570, NC-GYM-CARD-PROOF-571
pub fn parse(args: &[String]) -> Result<Command, ProofError> {
    let Some((command, after)) = args.split_first() else { return Ok(Command::Help) };
    let mut rest = Reader(after.iter());
    match command.as_str() {
        "help" | "--help" => match rest.next() {
            None => Ok(Command::Help),
            Some(argument) => unexpected("help", argument),
        },
        "generate" => generate(rest),
        "mutate" => mutate(rest),
        "check-stream" => {
            let mut dir = None;
            while let Some(argument) = rest.next() {
                positional("check-stream", argument, &mut dir)?;
            }
            Ok(Command::CheckStream { dir: required(dir, "check-stream: DIR")? })
        }
        "run" => run(rest),
        "export" => export(rest),
        "report" => report(rest),
        "check" => check(rest),
        "compare" => compare(rest),
        "attack" => attack(rest),
        "measure" => measure(rest),
        "life" => Ok(Command::Life(super::life::LifeArgs::parse(after)?)),
        "timed-life" => Ok(Command::TimedLife(super::measure::native::TimedLifeArgs::parse(after)?)),
        _ => Err(ProofError::usage(format!("{command:?} is no command; card-year help lists them"))),
    }
}

fn generate(mut rest: Reader) -> Result<Command, ProofError> {
    let (mut world, mut dir) = (WorldFlags::default(), None);
    while let Some(flag) = rest.next() {
        match flag {
            "--dir" => once(&mut dir, flag, rest.value(flag)?.into())?,
            _ if world.read(flag, &mut rest)? => {}
            _ => return unexpected("generate", flag),
        }
    }
    Ok(Command::Generate(GenerateArgs { world: world.choice()?, dir }))
}

fn mutate(mut rest: Reader) -> Result<Command, ProofError> {
    let (mut from, mut dir, mut mutation_seed, mut kinds) = (None, None, None, Vec::new());
    while let Some(flag) = rest.next() {
        match flag {
            "--from" => once(&mut from, flag, rest.value(flag)?.into())?,
            "--dir" => once(&mut dir, flag, rest.value(flag)?.into())?,
            "--mutation-seed" => once(&mut mutation_seed, flag, seed(flag, rest.value(flag)?)?)?,
            "--mutation" => {
                let text = rest.value(flag)?;
                let Some((kind, count)) = text.split_once(':').filter(|(kind, _)| !kind.is_empty()) else {
                    return Err(ProofError::usage(format!("{flag}: {text:?} is not KIND:COUNT")));
                };
                kinds.push((kind.to_owned(), number(flag, count)?));
            }
            _ => return unexpected("mutate", flag),
        }
    }
    if kinds.is_empty() {
        return Err(ProofError::usage("mutate: --mutation is missing"));
    }
    let request = MutationRequest { seed: required(mutation_seed, "mutate: --mutation-seed")?, kinds };
    Ok(Command::Mutate(MutateArgs { from: required(from, "mutate: --from")?, dir: required(dir, "mutate: --dir")?, request }))
}

fn run(mut rest: Reader) -> Result<Command, ProofError> {
    let mut world = WorldFlags::default();
    let (mut dir, mut partition, mut batch_size, mut ring_capacity, mut verify, mut invariants) = (None, None, None, None, None, None);
    let (mut keep_images, mut fresh, mut kill_seed, mut kills, mut plans, mut pause_at) = (None, None, None, None, Vec::new(), None);
    let (mut apply_rules, mut stop_at_epoch, mut unchecked_change) = (None, None, None);
    while let Some(flag) = rest.next() {
        match flag {
            "--dir" => once(&mut dir, flag, rest.value(flag)?.into())?,
            "--partition" => once(&mut partition, flag, numbers(flag, rest.value(flag)?)?)?,
            "--batch" => once(&mut batch_size, flag, number(flag, rest.value(flag)?)?)?,
            "--ring" => once(&mut ring_capacity, flag, number(flag, rest.value(flag)?)?)?,
            "--verify-ownership" => once(&mut verify, flag, ())?,
            "--check-invariants" => once(&mut invariants, flag, ())?,
            "--keep-images" => once(&mut keep_images, flag, epochs(flag, rest.value(flag)?)?)?,
            "--fresh" => once(&mut fresh, flag, ())?,
            "--kill-seed" => once(&mut kill_seed, flag, number(flag, rest.value(flag)?)?)?,
            "--kills" => once(&mut kills, flag, number(flag, rest.value(flag)?)?)?,
            "--kill-at" => plans.push(Plan::parse(rest.value(flag)?)?),
            "--pause-at" => once(&mut pause_at, flag, number(flag, rest.value(flag)?)?)?,
            "--apply-rules" => once(&mut apply_rules, flag, number(flag, rest.value(flag)?)?)?,
            "--stop-at-epoch" => once(&mut stop_at_epoch, flag, number(flag, rest.value(flag)?)?)?,
            "--unchecked-change" => once(&mut unchecked_change, flag, ())?,
            _ if world.read(flag, &mut rest)? => {}
            _ => return unexpected("run", flag),
        }
    }
    let kill = match (kill_seed, kills, plans.is_empty()) {
        (Some(_), _, false) => return Err(ProofError::usage("run: --kill-seed and --kill-at exclude each other")),
        (None, Some(_), _) => return Err(ProofError::usage("run: --kills needs --kill-seed")),
        (Some(_), Some(0), true) => return Err(ProofError::usage("run: --kills is at least 1")),
        (Some(seed), kills, true) => Some(KillChoice::Seeded { seed, kills: kills.unwrap_or(25) }),
        (None, None, false) => Some(KillChoice::Plans(plans)),
        (None, None, true) => None,
    };
    let not_in_a_kill_run = [
        ("--fresh", fresh.is_some()),
        ("--partition", partition.is_some()),
        ("--batch", batch_size.is_some()),
        ("--ring", ring_capacity.is_some()),
        ("--verify-ownership", verify.is_some()),
        ("--keep-images", keep_images.is_some()),
        ("this internal flag", pause_at.is_some()),
    ];
    if let (Some(_), Some((flag, _))) = (&kill, not_in_a_kill_run.iter().find(|(_, given)| *given)) {
        return Err(ProofError::usage(format!("run: a kill run excludes {flag}")));
    }
    let args = RunArgs {
        world: world.choice()?,
        dir,
        topology: Topology { partition, batch_size, ring_capacity, verify_ownership: verify.is_some() },
        check_invariants: invariants.is_some(),
        keep_images,
        fresh: fresh.is_some(),
        kill,
        pause_at,
        apply_rules,
        stop_at_epoch,
        unchecked_change: unchecked_change.is_some(),
    };
    super::run_cmd::check_change(&args)?;
    Ok(Command::Run(args))
}

fn export(mut rest: Reader) -> Result<Command, ProofError> {
    let (mut dir, mut epoch, mut out) = (None, None, None);
    while let Some(argument) = rest.next() {
        match argument {
            "--epoch" => once(&mut epoch, argument, number(argument, rest.value(argument)?)?)?,
            "--out" => once(&mut out, argument, rest.value(argument)?.into())?,
            _ => positional("export", argument, &mut dir)?,
        }
    }
    Ok(Command::Export { dir: required(dir, "export: DIR")?, epoch, out })
}

/// `DIR` without a manifest, `IMAGE` with one.
fn image_source(command: &str, path: Option<PathBuf>, manifest: Option<PathBuf>) -> Result<ImageSource, ProofError> {
    let path = required(path, &format!("{command}: DIR or IMAGE"))?;
    Ok(match manifest {
        None => ImageSource::Dir(path),
        Some(manifest) => ImageSource::Image { image: path, manifest },
    })
}

// @spec NC-GYM-CARD-PROOF-1020
fn report(mut rest: Reader) -> Result<Command, ProofError> {
    let kind = match rest.next() {
        Some("statements") => ReportKind::Statements,
        Some("decisions") => ReportKind::Decisions,
        Some("summary") => ReportKind::Summary,
        Some(argument) => return unexpected("report", argument),
        None => return Err(ProofError::usage("report: statements, decisions or summary is missing")),
    };
    let (mut path, mut manifest, mut account) = (None, None, None);
    while let Some(argument) = rest.next() {
        match argument {
            "--manifest" => once(&mut manifest, argument, rest.value(argument)?.into())?,
            "--account" => once(&mut account, argument, number(argument, rest.value(argument)?)?)?,
            _ => positional("report", argument, &mut path)?,
        }
    }
    if kind == ReportKind::Summary && account.is_some() {
        return Err(ProofError::usage("report summary counts the whole table and has no use for --account"));
    }
    Ok(Command::Report(ReportArgs { kind, source: image_source("report", path, manifest)?, account }))
}

// @spec NC-GYM-CARD-PROOF-1017
fn check(mut rest: Reader) -> Result<Command, ProofError> {
    let (mut path, mut manifest, mut epoch, mut previous) = (None, None, None, None);
    while let Some(argument) = rest.next() {
        match argument {
            "--manifest" => once(&mut manifest, argument, rest.value(argument)?.into())?,
            "--epoch" => once(&mut epoch, argument, number(argument, rest.value(argument)?)?)?,
            "--previous" => once(&mut previous, argument, rest.value(argument)?.into())?,
            _ => positional("check", argument, &mut path)?,
        }
    }
    if manifest.is_some() && epoch.is_some() {
        return Err(ProofError::usage("check: --epoch chooses an image of a run directory, and --manifest gives one image"));
    }
    Ok(Command::Check(CheckArgs { source: image_source("check", path, manifest)?, epoch, previous }))
}

fn compare(mut rest: Reader) -> Result<Command, ProofError> {
    let (mut dir, mut selection) = (None, None);
    while let Some(argument) = rest.next() {
        match argument {
            "--epochs" => {
                let read = match rest.value(argument)? {
                    "last" => EpochSelection::Last,
                    text => epochs(argument, text)?,
                };
                once(&mut selection, argument, read)?;
            }
            _ => positional("compare", argument, &mut dir)?,
        }
    }
    Ok(Command::Compare(CompareArgs { dir: required(dir, "compare: DIR")?, epochs: selection.unwrap_or(EpochSelection::Last) }))
}

fn attack(mut rest: Reader) -> Result<Command, ProofError> {
    let (mut names, mut scale, mut record, mut case, mut write_golden) = (Vec::new(), None, None, None, None);
    while let Some(argument) = rest.next() {
        match argument {
            "--scale" => {
                let name = rest.value(argument)?;
                let read = Scale::from_name(name).ok_or_else(|| ProofError::usage(format!("--scale: {name:?} is not fast, release or long")))?;
                once(&mut scale, argument, read)?;
            }
            "--record" => once(&mut record, argument, ())?,
            "--case" => once(&mut case, argument, rest.value(argument)?.to_owned())?,
            "--write-golden" => once(&mut write_golden, argument, ())?,
            _ if argument.is_empty() || argument.starts_with('-') => return unexpected("attack", argument),
            _ => names.push(argument),
        }
    }
    let mut suites = Vec::new();
    for name in names {
        match name {
            "all" => suites.extend(Suite::ALL_IN_PROCESS),
            _ => suites.push(Suite::from_name(name).ok_or_else(|| ProofError::usage(format!("attack: no suite is named {name:?}")))?),
        }
    }
    if suites.is_empty() {
        return Err(ProofError::usage("attack: SUITE is missing"));
    }
    if write_golden.is_some() {
        if suites != [Suite::Matrix] || scale.is_some() || record.is_some() || case.is_some() {
            return Err(ProofError::usage("attack: --write-golden goes with the suite matrix alone and with no other flag"));
        }
        return Ok(Command::WriteGolden);
    }
    if case.is_some() && suites.len() != 1 {
        return Err(ProofError::usage("attack: --case runs one case of one suite"));
    }
    // A row of the results stands for a whole suite with its floors.
    // @spec NC-GYM-CARD-PROOF-820
    if case.is_some() && record.is_some() {
        return Err(ProofError::usage("attack: --record enters a whole suite, so it excludes --case"));
    }
    Ok(Command::Attack(AttackArgs { suites, scale: scale.unwrap_or(Scale::Release), record: record.is_some(), case }))
}

fn measure(mut rest: Reader) -> Result<Command, ProofError> {
    let (mut results, mut world, mut lock, mut max_load_hundredths, mut wait_s, mut runs) = (None, None, None, None, None, None);
    while let Some(flag) = rest.next() {
        match flag {
            "--results" => once(&mut results, flag, rest.value(flag)?.into())?,
            "--world" => {
                let name = rest.value(flag)?;
                let known = [MeasuredWorld::Slice, MeasuredWorld::Year].into_iter().find(|w| w.name() == name);
                once(&mut world, flag, known.ok_or_else(|| ProofError::usage(format!("{flag}: {name:?} is not slice or year")))?)?;
            }
            "--lock" => once(&mut lock, flag, rest.value(flag)?.into())?,
            "--max-load" => {
                let text = rest.value(flag)?;
                let read = hundredths(text).ok_or_else(|| ProofError::usage(format!("{flag}: {text:?} is no number with at most two decimals")))?;
                once(&mut max_load_hundredths, flag, read)?;
            }
            "--wait" => once(&mut wait_s, flag, number(flag, rest.value(flag)?)?)?,
            "--runs" => once(&mut runs, flag, number(flag, rest.value(flag)?)?)?,
            _ => return unexpected("measure", flag),
        }
    }
    Ok(Command::Measure(MeasureArgs { results: required(results, "measure: --results")?, world, lock, max_load_hundredths, wait_s, runs }))
}

/// A decimal number with at most two decimals, times 100.
fn hundredths(text: &str) -> Option<u32> {
    let (whole, decimals) = text.split_once('.').unwrap_or((text, "0"));
    let decimals: u32 = match decimals.len() {
        1 => decimal::<u32>(decimals)?.wrapping_mul(10),
        2 => decimal(decimals)?,
        _ => return None,
    };
    decimal::<u32>(whole)?.checked_mul(100)?.checked_add(decimals)
}

/// The usage errors of `generate`, `mutate` and `run` that are found before a directory or a lock file exists. The
/// commands find them again, since suites call these without a command line; here they come before the look at
/// standard output (§2).
// @spec NC-GYM-CARD-PROOF-1027
fn check_request(command: &Command) -> Result<(), ProofError> {
    match command {
        Command::Generate(args) => generate_cmd::validate(&args.world),
        Command::Mutate(args) => {
            args.request.lines()?;
            if generate_cmd::same_directory(&args.from, &args.dir) {
                return Err(ProofError::usage(format!("--from and --dir name one directory, {}", args.dir.display())));
            }
            Ok(())
        }
        Command::Run(args) => {
            args.options().validate()?;
            super::run_cmd::check_change(args)?;
            args.kill.as_ref().map_or(Ok(()), schedule::check)?;
            generate_cmd::validate(&args.world)?;
            super::run_cmd::check_partitions(args)
        }
        _ => Ok(()),
    }
}

/// `check_limits` for the stream `run` is about to generate. A seeded kill run draws its plans from the stream, so
/// only the topology of its reference run is known here (§2.2, step 1).
// @spec NC-GYM-CARD-PROOF-1030
pub(super) fn check_before_generating(args: &RunArgs) -> Result<(), ProofError> {
    let slots = match &args.world {
        WorldChoice::Unspecified => WorldParams::slice().slot_count(),
        WorldChoice::Params { params, .. } => params.slot_count(),
        WorldChoice::Fixture(name) => generate_cmd::fixture(name)?.params.slot_count(),
    };
    let topology = match &args.kill {
        // Backwards, since of equal ones the last is taken.
        Some(KillChoice::Plans(plans)) => plans.iter().rev().max_by_key(|plan| plan.topology.partition.len()).map(|plan| plan.topology.to_topology()),
        _ => None,
    };
    Ok(check_limits(slots, topology.as_ref().unwrap_or(&args.topology))?)
}

/// Runs the command and prints what §2 says: the command's text to stdout, failed checks and the error, code
/// name and message last, to stderr. Returns the exit code (§2; PROOF-014 to PROOF-016, PROOF-419 to PROOF-421).
// @spec NC-GYM-CARD-PROOF-014, NC-GYM-CARD-PROOF-015, NC-GYM-CARD-PROOF-016, NC-GYM-CARD-PROOF-054, NC-GYM-CARD-PROOF-419, NC-GYM-CARD-PROOF-420, NC-GYM-CARD-PROOF-421, NC-GYM-CARD-PROOF-485
pub fn dispatch(command: Command) -> i32 {
    if let Err(e) = check_request(&command).and_then(|()| Ok(check_standard_output()?)) {
        return refuse(&e);
    }
    let out = &mut std::io::stdout();
    let ended = match command {
        Command::Help => print(out, &usage()).map(|()| CommandEnd::default()),
        Command::Generate(args) => generate_cmd::generate(&args, out),
        Command::Mutate(args) => generate_cmd::mutate(&args, out),
        Command::CheckStream { dir } => generate_cmd::check_stream(&dir, out),
        Command::Run(args) => super::run_cmd::run(&args, out),
        Command::Export { dir, epoch, out: to } => super::export_cmd::export(&dir, epoch, to.as_deref(), out),
        Command::Report(args) => super::report_cmd::report(&args, out),
        Command::Check(args) => super::check_cmd::check(&args, out),
        Command::Compare(args) => super::compare_cmd::compare(&args, out),
        Command::Attack(args) => super::attack_cmd::attack(&args, out),
        // The full matrix: goldens are written only when all its cells agree (§3).
        Command::WriteGolden => super::matrix::write_golden(Scale::Release, out),
        Command::Measure(args) => super::measure::measure(&args, out),
        Command::Life(args) => return super::life::life(&args),
        Command::TimedLife(args) => return super::measure::native::timed_life(&args),
    };
    match ended {
        Ok(end) => {
            end.failed.iter().for_each(|text| say(&format!("failed: {text}")));
            end.unavailable.iter().for_each(|text| say(&format!("not done: {text}")));
            end.exit_code()
        }
        Err(e) => refuse(&e),
    }
}

/// Prints a line to stderr. That it cannot be printed changes no exit code.
fn say(line: &str) {
    let _ = writeln!(std::io::stderr(), "{line}");
}

fn refuse(error: &ProofError) -> i32 {
    say(&error_line(error));
    error.exit
}

/// The line that ends stderr when an error ended a command: code name and message on one line (§2; PROOF-016, PROOF-485).
// @spec NC-GYM-CARD-PROOF-016, NC-GYM-CARD-PROOF-485
pub fn error_line(error: &ProofError) -> String {
    let text = error.to_string();
    format!("card-year: {}", text.split(['\n', '\r']).filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" "))
}

/// All of `src/main.rs`: parse, dispatch, exit code.
pub fn main() -> i32 {
    let args: Result<Vec<String>, _> = std::env::args_os().skip(1).map(|arg| arg.into_string()).collect();
    match args.map_err(|arg| ProofError::usage(format!("{arg:?} is not UTF-8"))).and_then(|args| parse(&args)) {
        Ok(command) => dispatch(command),
        Err(e) => refuse(&e),
    }
}
