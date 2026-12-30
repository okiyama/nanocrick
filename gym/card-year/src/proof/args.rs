// lane: proof-core
//! The arguments of each command, parsed (`proof-design.md` §2). `cli::parse` makes them, and suites that
//! run a command in process fill them in directly.

use super::plan::Plan;
use super::scale::Scale;
use super::suite::Suite;
use crate::run::{Options, Topology};
use crate::world::{MutationRequest, WorldParams};
use std::path::PathBuf;

/// One parsed command line (§2, first table).
#[derive(Clone, Debug)]
pub enum Command {
    /// `generate`.
    Generate(GenerateArgs),
    /// `mutate`.
    Mutate(MutateArgs),
    /// `check-stream DIR`.
    CheckStream {
        /// The run directory.
        dir: PathBuf,
    },
    /// `run`.
    Run(RunArgs),
    /// `export DIR [--epoch ID] [--out FILE]`.
    Export {
        /// The run directory.
        dir: PathBuf,
        /// `--epoch ID`; `None` is the last recorded state.
        epoch: Option<u64>,
        /// `None`: `DIR/export.bin`.
        out: Option<PathBuf>,
    },
    /// `report`.
    Report(ReportArgs),
    /// `check`.
    Check(CheckArgs),
    /// `compare`.
    Compare(CompareArgs),
    /// `attack SUITE…`.
    Attack(AttackArgs),
    /// `attack matrix --write-golden`.
    WriteGolden,
    /// `measure`.
    Measure(MeasureArgs),
    /// `life`, internal (PROOF-013).
    Life(super::life::LifeArgs),
    /// `timed-life`, internal: the recovering process of `measure` (§12.3).
    TimedLife(super::measure::native::TimedLifeArgs),
    /// `help`, `--help` or no argument: the usage text.
    Help,
}

/// `WORLD`: which stream the flags ask for (§2; PROOF-002, PROOF-003).
#[derive(Clone, Debug, PartialEq)]
pub enum WorldChoice {
    /// No flag of `WORLD` was given.
    Unspecified,
    /// `--world` or parameter flags.
    Params {
        /// Name of the set the flags start from; part of the default directory's name.
        name: String,
        /// The set with the flags applied.
        params: WorldParams,
    },
    /// `--fixture NAME`, a name [`super::fixtures::fixture`] knows.
    Fixture(String),
}

/// `generate [WORLD] [--dir DIR]`.
#[derive(Clone, Debug, PartialEq)]
pub struct GenerateArgs {
    /// The stream.
    pub world: WorldChoice,
    /// `None`: the default directory (PROOF-004, PROOF-005).
    pub dir: Option<PathBuf>,
}

/// `mutate --from DIR --dir DIR --mutation KIND:COUNT … --mutation-seed S`.
#[derive(Clone, Debug, PartialEq)]
pub struct MutateArgs {
    /// The base stream's directory.
    pub from: PathBuf,
    /// The target directory.
    pub dir: PathBuf,
    /// The request.
    pub request: MutationRequest,
}

/// Which epochs an option selects, by epoch id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EpochSelection {
    /// `last`: the last entry of the barrier list; `compare` only.
    Last,
    /// `all`.
    All,
    /// `LIST`.
    Ids(Vec<u64>),
}

/// How `run` is killed (§5.1, §5.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KillChoice {
    /// `--kill-seed K [--kills M]`; `M` defaults to 25.
    Seeded {
        /// `K`.
        seed: u64,
        /// `M`, at least 1.
        kills: u32,
    },
    /// `--kill-at PLAN …`, one per life.
    Plans(Vec<Plan>),
}

/// `run …`.
#[derive(Clone, Debug)]
pub struct RunArgs {
    /// The stream.
    pub world: WorldChoice,
    /// `None`: the default directory.
    pub dir: Option<PathBuf>,
    /// `TOPOLOGY`.
    pub topology: Topology,
    /// `--check-invariants`.
    pub check_invariants: bool,
    /// `--keep-images`; never [`EpochSelection::Last`].
    pub keep_images: Option<EpochSelection>,
    /// `--fresh`.
    pub fresh: bool,
    /// `--kill-seed` or `--kill-at`.
    pub kill: Option<KillChoice>,
    /// `--pause-at P`, internal (§5.2).
    pub pause_at: Option<u64>,
    /// `--apply-rules V`.
    pub apply_rules: Option<u32>,
    /// `--stop-at-epoch ID`.
    pub stop_at_epoch: Option<u64>,
    /// `--unchecked-change`.
    pub unchecked_change: bool,
}

impl RunArgs {
    /// The options these arguments give to `start`, for a run without a kill.
    // @spec NC-GYM-CARD-PROOF-1245, NC-GYM-CARD-PROOF-1250
    pub fn options(&self) -> Options {
        let RunArgs { topology, apply_rules, stop_at_epoch, unchecked_change, .. } = self;
        Options { topology: topology.clone(), stop_at_epoch: *stop_at_epoch, apply_version: *apply_rules, unchecked_change: *unchecked_change }
    }
}

/// `DIR` or `IMAGE --manifest FILE`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImageSource {
    /// A run directory: its last recorded state, or a refusal.
    Dir(PathBuf),
    /// An image or export outside a run directory.
    Image {
        /// The image.
        image: PathBuf,
        /// Its stream's manifest.
        manifest: PathBuf,
    },
}

/// What `report` renders.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReportKind {
    /// `statements` (PROOF-010).
    Statements,
    /// `decisions` (PROOF-011).
    Decisions,
    /// `summary` (PROOF-012).
    Summary,
}

/// `report …`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportArgs {
    /// What to render.
    pub kind: ReportKind,
    /// From where.
    pub source: ImageSource,
    /// `--account A`; `None` is every account.
    pub account: Option<u32>,
}

/// `check …`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckArgs {
    /// What to check.
    pub source: ImageSource,
    /// `--epoch ID` of a run directory; `None` is the last recorded state.
    pub epoch: Option<u64>,
    /// `--previous IMAGE`.
    pub previous: Option<PathBuf>,
}

/// `compare DIR [--epochs …]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompareArgs {
    /// The run directory.
    pub dir: PathBuf,
    /// Default [`EpochSelection::Last`].
    pub epochs: EpochSelection,
}

/// `attack SUITE… [--scale S] [--record] [--case ID]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttackArgs {
    /// The suites, `all` already replaced by [`Suite::ALL_IN_PROCESS`].
    pub suites: Vec<Suite>,
    /// Default [`Scale::Release`].
    pub scale: Scale,
    /// `--record`: append one row per suite to `RESULTS.md`.
    pub record: bool,
    /// `--case ID`: one case of one suite, without floors.
    pub case: Option<String>,
}

/// `--world` of `measure`: the parameter set measured (§12.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeasuredWorld {
    /// `slice`, also without the flag.
    Slice,
    /// `year`.
    Year,
}

impl MeasuredWorld {
    /// The name on the command line, in the section and of the parameter set.
    pub fn name(self) -> &'static str {
        match self {
            MeasuredWorld::Slice => "slice",
            MeasuredWorld::Year => "year",
        }
    }
}

/// `measure …` (§12.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeasureArgs {
    /// `--results FILE`.
    pub results: PathBuf,
    /// `--world slice|year`; `slice` when absent.
    pub world: Option<MeasuredWorld>,
    /// `--lock FILE`.
    pub lock: Option<PathBuf>,
    /// `--max-load L`, in hundredths, since no floating point is used.
    pub max_load_hundredths: Option<u32>,
    /// `--wait S`, seconds.
    pub wait_s: Option<u64>,
    /// `--runs R`.
    pub runs: Option<u32>,
}
