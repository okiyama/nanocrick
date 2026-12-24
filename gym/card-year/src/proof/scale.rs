// lane: proof-core
//! Scales and the one table of scale constants (`proof-design.md` §3, §15). What a tier covers is read here.

use super::suite::Suite;

/// How much a suite runs; a larger scale adds to the smaller ones (§1.3; PROOF-457).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Scale {
    /// The merge gate.
    Fast,
    /// The default of `card-year attack`.
    Release,
    /// Hours.
    Long,
}

impl Scale {
    /// `fast`, `release` or `long`.
    pub const fn name(self) -> &'static str {
        match self {
            Scale::Fast => "fast",
            Scale::Release => "release",
            Scale::Long => "long",
        }
    }
    /// The scale of a name.
    pub fn from_name(name: &str) -> Option<Scale> {
        [Scale::Fast, Scale::Release, Scale::Long].into_iter().find(|scale| scale.name() == name)
    }
}

/// The numbers §3 and §15 give a scale. Suites add rows when their designs settle them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScaleConstants {
    /// Seeded kill schedules per stream (§3; PROOF-150, PROOF-151, PROOF-461).
    pub kill_seeds: u32,
    /// Kills per seeded schedule (§5.1).
    pub kills_per_run: u32,
    /// Kills of the one schedule over `slice`, 0 for none (PROOF-152).
    pub slice_kills: u32,
    /// Step between the lengths at which a header write is torn (§3; PROOF-155, PROOF-156).
    pub header_tear_step: u32,
    /// Subsets of unsynced writes per power cut (§3).
    pub power_subsets: u32,
}

/// The constants of a scale.
pub const fn constants(scale: Scale) -> ScaleConstants {
    let c = ScaleConstants { kill_seeds: 3, kills_per_run: 25, slice_kills: 0, header_tear_step: 8, power_subsets: 3 };
    match scale {
        Scale::Fast => c,
        Scale::Release => ScaleConstants { kill_seeds: 20, header_tear_step: 1, power_subsets: 8, ..c },
        Scale::Long => ScaleConstants { kill_seeds: 100, slice_kills: 300, header_tear_step: 1, power_subsets: 64, ..c },
    }
}

/// The floor of a conditional assertion (§1.3; PROOF-142, PROOF-143).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Floor {
    /// The suite.
    pub suite: Suite,
    /// The assertion's name in the suite's report.
    pub assertion: &'static str,
    /// The floors at `fast`, `release` and `long`, each at least 1.
    pub floors: [u64; 3],
}

/// Every conditional assertion of every suite. An assertion a suite reports as conditional must have a row.
pub const FLOORS: &[Floor] = &[
    // Those of `parent::assertion::CONDITIONAL`. Every floor is the least there can be until a full run has shown
    // how often each condition holds.
    at_least_once(Suite::Kills, "survivor's ingress offset"),
    at_least_once(Suite::Kills, "survivor's header equals the reference"),
    at_least_once(Suite::Kills, "no image for survivor 0"),
    at_least_once(Suite::Kills, "resumed at the survivor's offset"),
    at_least_once(Suite::Kills, "first epoch after the survivor"),
    at_least_once(Suite::Kills, "a life resumed above record 0"),
];

const fn at_least_once(suite: Suite, assertion: &'static str) -> Floor {
    Floor { suite, assertion, floors: [1, 1, 1] }
}
