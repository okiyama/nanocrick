// lane: proof-core
//! `card-year generate`, `mutate` and `check-stream` (`proof-design.md` §2).

use super::args::{GenerateArgs, MutateArgs, WorldChoice};
use super::common::{hex, print};
use super::fixtures::{self, Fixture};
use super::{rundir, CommandEnd, ProofError};
use crate::run::{files, kind};
use crate::world::purchases::largest_count;
use crate::world::{self, Manifest, OracleModel, WorldParams};
use nanocrick::NcError;
use std::io::Write;
use std::path::{Path, PathBuf};

/// The parent of the default directories, below the current directory (§2).
const DEFAULT_PARENT: &str = "target/card-year";

pub(super) fn fixture(name: &str) -> Result<Fixture, ProofError> {
    fixtures::fixture(name).ok_or_else(|| ProofError::usage(format!("no fixture is named {name:?}")))
}

/// Refuses parameters outside their ranges; touches no file (§2; PROOF-526).
// @spec NC-GYM-CARD-PROOF-526
pub(super) fn validate(world: &WorldChoice) -> Result<(), ProofError> {
    match world {
        WorldChoice::Unspecified => Ok(()),
        WorldChoice::Params { params, .. } => Ok(params.validate()?),
        WorldChoice::Fixture(name) => Ok(fixture(name)?.params.validate()?),
    }
}

/// Whether the stream of a choice still has to be made in `dir`, and could be: the oracle takes its parameters (70), and
/// the approval slots hold its purchases (64). Touches no file; the generator makes the same checks again
/// (§2; PROOF-980). Returns whether it has to be made.
// @spec NC-GYM-CARD-PROOF-980
pub(super) fn makeable(world: &WorldChoice, dir: &Path) -> Result<bool, ProofError> {
    if kind::entry(&dir.join(files::MANIFEST))?.is_some() {
        return Ok(false);
    }
    let params = params(world)?;
    OracleModel::new(&params)?;
    params.check_approvals(largest_count(&params))?;
    Ok(true)
}

/// The parameters of the world, or of the base of a mutated fixture.
pub(super) fn params(world: &WorldChoice) -> Result<WorldParams, ProofError> {
    match world {
        WorldChoice::Unspecified => Ok(WorldParams::slice()),
        WorldChoice::Params { params, .. } => Ok(params.clone()),
        WorldChoice::Fixture(name) => Ok(fixture(name)?.params),
    }
}

/// The directory a choice of stream belongs to when `--dir` is not given (§2; PROOF-004, PROOF-005).
// @spec NC-GYM-CARD-PROOF-004, NC-GYM-CARD-PROOF-005
pub fn default_dir(world: &WorldChoice) -> Result<PathBuf, ProofError> {
    let name = match world {
        WorldChoice::Unspecified => rundir::default_name("slice", &WorldParams::slice(), None)?,
        WorldChoice::Params { name, params } => rundir::default_name(name, params, None)?,
        WorldChoice::Fixture(name) => {
            let fixture = fixture(name)?;
            rundir::default_name(name, &fixture.params, fixture.mutations.as_ref())?
        }
    };
    Ok(Path::new(DEFAULT_PARENT).join(name))
}

/// Writes the chosen stream into `dir`, or finds it there; the caller holds `command.lock` (PROOF-002, PROOF-003, PROOF-046).
// @spec NC-GYM-CARD-PROOF-002, NC-GYM-CARD-PROOF-003, NC-GYM-CARD-PROOF-531, NC-GYM-CARD-PROOF-532
pub fn materialize(world: &WorldChoice, dir: &Path) -> Result<Manifest, ProofError> {
    match world {
        WorldChoice::Unspecified => Ok(world::generate(&WorldParams::slice(), dir)?),
        WorldChoice::Params { params, .. } => Ok(world::generate(params, dir)?),
        WorldChoice::Fixture(name) => fixtures::make(&fixture(name)?, dir),
    }
}

/// The directory of a command that may make it, locked. The request has been accepted by then (§2; PROOF-529).
pub(super) fn open_dir(dir: &Path) -> Result<rundir::CommandLock, ProofError> {
    std::fs::create_dir_all(dir).map_err(|e| NcError::io(dir.display(), e))?;
    rundir::lock_command(dir)
}

fn describe(dir: &Path, manifest: &Manifest) -> String {
    format!(
        "directory  {}\nidentity   {}\nstream     {} records, {} bytes\n",
        dir.display(),
        hex(&manifest.identity()),
        manifest.records.total,
        manifest.ingress_bytes
    )
}

/// `card-year generate`.
// @spec NC-GYM-CARD-PROOF-017, NC-GYM-CARD-PROOF-020, NC-GYM-CARD-PROOF-529
pub fn generate(args: &GenerateArgs, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    validate(&args.world)?;
    let dir = args.dir.clone().map_or_else(|| default_dir(&args.world), Ok)?;
    makeable(&args.world, &dir)?;
    let _lock = open_dir(&dir)?;
    let manifest = materialize(&args.world, &dir)?;
    print(out, &describe(&dir, &manifest))?;
    Ok(CommandEnd::default())
}

/// Whether two paths name one directory: by their text, whether or not it exists, or once links are resolved.
fn same_directory(a: &Path, b: &Path) -> bool {
    a == b || matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

/// `card-year mutate` (PROOF-006).
// @spec NC-GYM-CARD-PROOF-006, NC-GYM-CARD-PROOF-017, NC-GYM-CARD-PROOF-020, NC-GYM-CARD-PROOF-527, NC-GYM-CARD-PROOF-528, NC-GYM-CARD-PROOF-529, NC-GYM-CARD-PROOF-539, NC-GYM-CARD-PROOF-574
pub fn mutate(args: &MutateArgs, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    args.request.lines()?;
    if same_directory(&args.from, &args.dir) {
        return Err(ProofError::usage(format!("--from and --dir name one directory, {}", args.dir.display())));
    }
    let _lock = open_dir(&args.dir)?;
    let manifest = world::mutate(&args.from, &args.dir, &args.request)?;
    print(out, &describe(&args.dir, &manifest))?;
    Ok(CommandEnd::default())
}

/// `card-year check-stream` (PROOF-007, PROOF-008).
// @spec NC-GYM-CARD-PROOF-007, NC-GYM-CARD-PROOF-008
pub fn check_stream(dir: &Path, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let manifest = Manifest::read(&dir.join(files::MANIFEST))?;
    let broken = world::check(&dir.join(files::INGRESS), &manifest)?;
    let mut end = CommandEnd::default();
    let mut text = String::new();
    for b in &broken {
        let place = b.position.map_or_else(String::new, |position| format!(" at record {position}"));
        text += &format!("W{} broken{place}\n", b.property);
        end.failed.push(format!("property W{}: required to hold, found broken{place}", b.property));
    }
    if broken.is_empty() {
        text += "well formed\n";
    }
    print(out, &text)?;
    Ok(end)
}
