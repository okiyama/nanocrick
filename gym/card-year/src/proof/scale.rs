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
    /// Seeded schedules over `payments` (PROOF-621).
    pub payments_kill_seeds: u32,
    /// Seeded schedules over `hostile-payments` (PROOF-620, PROOF-621).
    pub hostile_payments_kill_seeds: u32,
    /// Kills of the one schedule over `year`, 0 for none (PROOF-622).
    pub year_kills: u32,
    /// Seeded schedules over `expiry` (PROOF-1227).
    pub expiry_kill_seeds: u32,
    /// Step between the lengths at which a header write is torn (§3; PROOF-155, PROOF-156).
    pub header_tear_step: u32,
    /// Subsets of unsynced writes per power cut (§3).
    pub power_subsets: u32,
}

/// The constants of a scale.
pub const fn constants(scale: Scale) -> ScaleConstants {
    let fast = ScaleConstants {
        kill_seeds: 3,
        kills_per_run: 25,
        slice_kills: 0,
        payments_kill_seeds: 0,
        hostile_payments_kill_seeds: 1,
        year_kills: 0,
        expiry_kill_seeds: 0,
        header_tear_step: 8,
        power_subsets: 3,
    };
    let release = ScaleConstants {
        kill_seeds: 20,
        payments_kill_seeds: 5,
        hostile_payments_kill_seeds: 5,
        expiry_kill_seeds: 3,
        header_tear_step: 1,
        power_subsets: 8,
        ..fast
    };
    match scale {
        Scale::Fast => fast,
        Scale::Release => release,
        Scale::Long => ScaleConstants { kill_seeds: 100, slice_kills: 300, year_kills: 100, power_subsets: 64, ..release },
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
    // `kills` and `barriers`: the names of `parent::assertion::CONDITIONAL`.
    // `kills`: half of what `attack kills` evaluates over the streams of the rules versions 1 to 4, in the order of the rows:
    // measured at `fast` 169, 169, 27, 163, 73 and 10, and at `release` 2226, 2226, 128, 1929, 1093 and 96. The two cases over
    // F0 are 4, 4, 2, 6, 4 and 1 of them, and the two over L26 are 4, 4, 2, 6, 5 and 1, the same at every scale. The four over
    // `expiry` are 73, 73, 4, 69, 58 and 3 of those at `release`. `long` is
    // computed, not measured, from runs over an engine whose first commit after a restart wrote in place; at `release`
    // that moves the fourth and the fifth by about one in a hundred. The parts of `long`: 9919, 9919,
    // 391, 8415, 4104 and 401 of rules version 1 alone at `3aa6f90`; 245, 245, 12, 222, 182 and 11 of the version-2 cases
    // of `release`, which `long` has too; 100, 100, 0, 86, 71 and 1 of the schedule over `year`; and those of F0, L26 and
    // `expiry`.
    Floor { suite: Suite::Kills, assertion: "survivor's ingress offset", floors: [84, 1113, 5172] },
    Floor { suite: Suite::Kills, assertion: "survivor's header equals the reference", floors: [84, 1113, 5172] },
    Floor { suite: Suite::Kills, assertion: "no image for survivor 0", floors: [13, 64, 205] },
    Floor { suite: Suite::Kills, assertion: "resumed at the survivor's offset", floors: [81, 964, 4402] },
    Floor { suite: Suite::Kills, assertion: "first epoch after the survivor", floors: [36, 546, 2212] },
    Floor { suite: Suite::Kills, assertion: "a life resumed above record 0", floors: [5, 48, 209] },
    // `barriers`: half of the cases in which `attack barriers` made each check over real processes: at `fast` 359, 359,
    // 36, 395 and 386 of 395, at `release` 2562, 2562, 147, 2709 and 2700 of 2709. A lost epoch, call or tear fails the
    // suite by exact counts (PROOF-781 to PROOF-787, PROOF-830) and not here. `long` has not run (`proof-design.md` §13.2); the
    // floor of `release` bounds it from below until it has.
    Floor { suite: Suite::Barriers, assertion: "survivor's ingress offset", floors: [179, 1281, 1281] },
    Floor { suite: Suite::Barriers, assertion: "survivor's header equals the reference", floors: [179, 1281, 1281] },
    Floor { suite: Suite::Barriers, assertion: "no image for survivor 0", floors: [18, 73, 73] },
    Floor { suite: Suite::Barriers, assertion: "resumed at the survivor's offset", floors: [197, 1354, 1354] },
    Floor { suite: Suite::Barriers, assertion: "first epoch after the survivor", floors: [193, 1350, 1350] },
    // `sim`: half of what the suite evaluated at each scale (the counts follow from the case lists: 12/96/768 refused
    // and sinks unchanged, 24/192/1536 flips rejected, 253/1293/4107 resume offsets, 307/1365/4251 restarts, outputs
    // and invariants, 319/1461/5019 commit orders, 4 command exits).
    // `power`: half of what the suite evaluated at each scale: 4040, 8080 and 53328 survivors, restarts, outputs and
    // invariants, 846, 1551 and 9447 controls.
    Floor { suite: Suite::Sim, assertion: "refused", floors: [6, 48, 384] },
    Floor { suite: Suite::Sim, assertion: "sinks-unchanged", floors: [6, 48, 384] },
    Floor { suite: Suite::Sim, assertion: "flip-rejected", floors: [12, 96, 768] },
    Floor { suite: Suite::Sim, assertion: "resume-offset", floors: [126, 646, 2053] },
    Floor { suite: Suite::Sim, assertion: "restart-finishes", floors: [153, 682, 2125] },
    Floor { suite: Suite::Sim, assertion: "outputs-equal", floors: [153, 682, 2125] },
    Floor { suite: Suite::Sim, assertion: "invariants", floors: [153, 682, 2125] },
    Floor { suite: Suite::Sim, assertion: "commit-order", floors: [159, 730, 2509] },
    Floor { suite: Suite::Sim, assertion: "command-exit", floors: [2, 2, 2] },
    Floor { suite: Suite::Power, assertion: "survivor-allowed", floors: [2020, 4040, 26664] },
    Floor { suite: Suite::Power, assertion: "restart-finishes", floors: [2020, 4040, 26664] },
    Floor { suite: Suite::Power, assertion: "outputs-equal", floors: [2020, 4040, 26664] },
    Floor { suite: Suite::Power, assertion: "invariants", floors: [2020, 4040, 26664] },
    Floor { suite: Suite::Power, assertion: "control-short-or-right", floors: [423, 775, 4723] },
    // `errors`: half of the 2576 and 10032 cases of an injected error at `fast` and `release`; `long` runs each case of
    // `release` in four partitions. The exact number is held by the two splits (PROOF-949). The small groups have no such
    // plan, so their floor is their whole number.
    Floor { suite: Suite::Errors, assertion: "reports-the-error", floors: [1288, 5016, 20064] },
    Floor { suite: Suite::Errors, assertion: "no-panic", floors: [1288, 5016, 20064] },
    Floor { suite: Suite::Errors, assertion: "no-call-after", floors: [1288, 5016, 20064] },
    Floor { suite: Suite::Errors, assertion: "counted-output-synced", floors: [1288, 5016, 20064] },
    Floor { suite: Suite::Errors, assertion: "resumes-from-predicted", floors: [1288, 5016, 20064] },
    Floor { suite: Suite::Errors, assertion: "restart-finishes", floors: [1288, 5016, 20064] },
    Floor { suite: Suite::Errors, assertion: "outputs-equal", floors: [1288, 5016, 20064] },
    Floor { suite: Suite::Errors, assertion: "outputs-durable", floors: [1288, 5016, 20064] },
    Floor { suite: Suite::Errors, assertion: "invariants", floors: [1288, 5016, 20064] },
    Floor { suite: Suite::Errors, assertion: "oracle-agrees", floors: [2, 4, 4] },
    Floor { suite: Suite::Errors, assertion: "limit-fails", floors: [4, 4, 4] },
    Floor { suite: Suite::Errors, assertion: "limit-recovers", floors: [4, 4, 4] },
    Floor { suite: Suite::Errors, assertion: "adapter-passes-on", floors: [6, 6, 6] },
    Floor { suite: Suite::Errors, assertion: "survives-the-cut", floors: [2, 2, 2] },
    Floor { suite: Suite::Errors, assertion: "loses-both-images", floors: [1, 1, 1] },
    // `change`: the runs of §9.7 over Y1 and Z, with `limits` from `release` on and every offered barrier of it at `long`.
    Floor { suite: Suite::Change, assertion: "throughout-equals-oracle", floors: [2, 3, 3] },
    Floor { suite: Suite::Change, assertion: "changed-equals-throughout", floors: [101, 109, 320] },
    Floor { suite: Suite::Change, assertion: "must-differ-and-does", floors: [10, 15, 15] },
    Floor { suite: Suite::Change, assertion: "invariants", floors: [101, 109, 320] },
    Floor { suite: Suite::Change, assertion: "lives-and-records", floors: [113, 127, 338] },
    // Those of `external::CONDITIONAL`, from the one full pass its lane made.
    Floor { suite: Suite::External, assertion: "resumed at the survivor", floors: [4, 4, 4] },
    Floor { suite: Suite::External, assertion: "the surviving header equals the reference", floors: [4, 4, 4] },
    Floor { suite: Suite::External, assertion: "the first epoch committed follows the survivor", floors: [1, 1, 1] },
];
