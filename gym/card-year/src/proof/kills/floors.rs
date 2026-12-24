// lane: proof-kill
//! Where the kills of each rules version landed, and how many must (`proof-design.md` §5.5, *A floor for each rules version*).

use super::super::life::Phase;
use super::super::parent::KillRun;
use super::super::{Scale, SuiteReport};
use super::{landed, version_of, KillCase, Schedule};

/// The places a kill can land in, in the order of the tables here.
pub(crate) const PLACES: [(Phase, &str); 6] = [
    (Phase::Commit, "commit"),
    (Phase::Restore, "restore"),
    (Phase::Source, "source"),
    (Phase::Egress, "egress"),
    (Phase::Dlq, "dlq"),
    (Phase::Tick, "tick"),
];

/// The kills of rules versions 1 and 2 that landed in each place when the suite was measured at `fast` and at `release`.
/// `long` contains every case of `release` and has its floors; it has no numbers of its own here.
pub(crate) const MEASURED: [[[u64; 6]; 2]; 2] = [[[39, 28, 34, 19, 5, 14], [518, 373, 405, 220, 35, 202]], [[14, 4, 8, 3, 18, 3], [87, 36, 45, 36, 20, 31]]];

/// The least number of kills of a version in a place: half of what was measured, and at least 1.
// @spec NC-GYM-CARD-PROOF-901
pub(crate) fn floor(version: u32, place: usize, scale: Scale) -> u64 {
    let measured_at = usize::from(scale != Scale::Fast);
    (MEASURED[version as usize - 1][measured_at][place] / 2).max(1)
}

/// The kills counted, by rules version and place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Landings(pub [[u64; 6]; 2]);

impl Landings {
    /// Adds the kills of a run, unless its case is one of those aimed at a payment.
    // @spec NC-GYM-CARD-PROOF-902
    pub(crate) fn add(&mut self, case: &KillCase, run: &KillRun) {
        if matches!(case.schedule, Schedule::Aimed | Schedule::Uncredited) {
            return;
        }
        let Some(version) = version_of(case.stream) else { return };
        for (_, seen) in run.lives.iter().filter_map(landed) {
            // The phase `after` is no place.
            if let Some(place) = PLACES.iter().position(|(phase, _)| *phase == seen.phase) {
                self.0[version as usize - 1][place] += 1;
            }
        }
    }
}

/// Prints the count and the floor of each version and place, and enters the check of each.
// @spec NC-GYM-CARD-PROOF-900, NC-GYM-CARD-PROOF-903
pub(crate) fn judge(report: &mut SuiteReport, landings: &Landings) {
    for (version, counts) in (1..).zip(landings.0) {
        for (place, ((_, phase), landed)) in PLACES.iter().zip(counts).enumerate() {
            let line = format!("rules version {version}, phase {phase}: {landed} landed");
            if report.single_case {
                report.notes.push(format!("{line}, no floor for a single case"));
                continue;
            }
            let floor = floor(version, place, report.scale);
            report.notes.push(format!("{line}, floor {floor}"));
            let name = name(version, phase);
            report.floor(&name, 1);
            report.assert(&name, landed >= floor, || format!("{name}: {landed} landed, and the floor is {floor}"));
        }
    }
}

/// The name of the check of a version and a place.
pub(crate) fn name(version: u32, place: &str) -> String {
    format!("rules version {version}: enough kills landed in the phase {place}")
}
