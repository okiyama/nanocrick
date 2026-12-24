// lane: proof-kill
//! The kills aimed at a payment around its credit (`proof-design.md` §5.5, *Kills aimed at a payment*).

use super::super::image::Image;
use super::super::life::{Evidence, Phase};
use super::super::parent::{Checked, KillRun};
use super::super::plan::{Cut, Kill, KillClass, KillIndex, Plan};
use super::super::predict::Prediction;
use super::{in_turn, landed};
use crate::wire::{field, SlotKind};

/// The payment stands in the image of an aimed epoch as stated.
pub(crate) const VALUES: &str = "the payment stands in the image as stated";
/// Statement 1 has the payment once.
pub(crate) const STATEMENT: &str = "statement 1 has the payment once";
/// The kills of the list landed, each and in order.
pub(crate) const ALL_LANDED: &str = "every aimed kill landed";

/// A payment case under aimed kills, with what its images must hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Aimed {
    /// The payment case.
    pub stream: &'static str,
    /// The first aimed epoch; the second is the next.
    pub first: u64,
    /// Whether the first aimed interval has a TICK.
    pub ticks: bool,
    /// The fields of [`FIELDS`] in the images of the two aimed epochs.
    pub values: [[i64; 5]; 2],
    /// `flags` of statement 1 at the end.
    pub flags: i64,
}

/// The fields of the LEDGER slot of account 0 whose values are stated.
pub(crate) const FIELDS: [&str; 5] = ["payments_window", "payment_next", "cycle_payments", "posted_balance", "past_due"];

/// The table of `proof-design.md` §5.5, worked out by hand from the rules.
pub(crate) const AIMED: [Aimed; 3] = [
    Aimed { stream: "P1", first: 25, ticks: true, values: [[0, 1, 2_500, 27_500, 0], [0, 1, 2_500, 27_500, 0]], flags: 0 },
    Aimed { stream: "P2", first: 25, ticks: true, values: [[2_500, 1, 0, 30_000, 1], [0, 1, 2_500, 27_500, 1]], flags: 1 },
    Aimed { stream: "P21", first: 12, ticks: false, values: [[2_500, 1, 0, 30_000, 0], [0, 1, 2_500, 27_500, 0]], flags: 0 },
];

/// Looks at an image of an aimed epoch in each case: the kills from the header write of the commit of `g` on.
pub(crate) const LOOKS: u64 = 49;

/// The last call of a commit that is killed: the header write, which installs the image. The table is a single page.
const HEADER_WRITE: u64 = 10;
/// Calls of a restore from two images.
const RESTORE_CALLS: u64 = 17;
/// Where the first write of slots is torn: in the middle of the LEDGER slot of account 0.
const TORN_AT: u64 = 224;
/// The LEDGER slot of account 0, and its statement 1.
const LEDGER: u32 = 3;
const STATEMENT_1: u32 = 6;

/// One kill of the list, by what its evidence has to show.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    /// The slots of the first commit, torn.
    Torn(u64),
    /// The last TICK of the interval, or the first.
    Tick(u64, Which),
    /// The pull that starts at the CHECKPOINT.
    Pull(u64),
    /// A call of the commit of the epoch.
    Commit(u64, u64),
    /// A call of the restore of the epoch.
    Restore(u64, u64),
    /// Right after the restore of the epoch.
    After(u64),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Which {
    First,
    Last,
}

impl Aimed {
    /// The list of `proof-design.md` §5.5, in its order.
    fn steps(&self) -> Vec<Step> {
        let g = self.first;
        let both = |g| {
            let commit = (0..=HEADER_WRITE).map(move |call| Step::Commit(g, call));
            commit.chain((0..RESTORE_CALLS).map(move |call| Step::Restore(g, call))).chain([Step::After(g)])
        };
        let mut steps = vec![Step::Torn(g)];
        steps.extend(self.ticks.then_some(Step::Tick(g, Which::Last)));
        steps.push(Step::Pull(g));
        steps.extend(both(g));
        steps.push(Step::Tick(g + 1, Which::First));
        steps.extend(both(g + 1));
        steps
    }
}

impl Step {
    /// The kill of the step over its stream; `None` when the stream has no such place.
    fn kill(self, stream: &Prediction) -> Option<Kill> {
        let kill = |class, epoch_id, index, cut| Some(Kill { class, epoch_id, index, cut });
        let checkpoint = |id| stream.barriers.iter().find(|b| b.epoch_id == id).map(|b| b.position);
        match self {
            Step::Torn(g) => kill(KillClass::Commit, g, KillIndex::At(4), Cut::Bytes(TORN_AT)),
            Step::Tick(g, which) => {
                let (from, to) = (checkpoint(g - 1)?, checkpoint(g)?);
                let mut ticks = stream.ticks.iter().copied().filter(|t| (from..to).contains(t));
                let tick = if which == Which::First { ticks.next() } else { ticks.next_back() };
                kill(KillClass::Tick, g, KillIndex::At(tick?), Cut::Whole)
            }
            Step::Pull(g) => kill(KillClass::Source, g, KillIndex::At(checkpoint(g)?), Cut::Whole),
            Step::Commit(g, call) => kill(KillClass::Commit, g, KillIndex::At(call), Cut::Whole),
            Step::Restore(g, call) => kill(KillClass::Restore, g, KillIndex::At(call), Cut::Whole),
            Step::After(g) => kill(KillClass::Restore, g, KillIndex::After, Cut::Whole),
        }
    }
    /// Whether the evidence shows this step. Before a commit it names the epoch before, and in a restore none; where a TICK
    /// and a pull have to lie is for the check that each kill landed as planned.
    fn seen_in(self, seen: &Evidence) -> bool {
        let at = |phase, epoch_id| seen.phase == phase && seen.epoch_id == epoch_id;
        match self {
            Step::Torn(g) => at(Phase::Commit, g) && seen.ordinal == 4 && seen.write.is_some_and(|(_, length, written)| written == TORN_AT && written < length),
            Step::Tick(g, _) => at(Phase::Tick, g - 1),
            Step::Pull(g) => at(Phase::Source, g - 1),
            Step::Commit(g, call) => at(Phase::Commit, g) && seen.ordinal == call && (call == HEADER_WRITE) == (seen.call == "header"),
            Step::Restore(_, call) => at(Phase::Restore, 0) && seen.ordinal == call,
            Step::After(g) => at(Phase::After, g) && seen.calls == Some(RESTORE_CALLS),
        }
    }
}

impl std::fmt::Display for Step {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Step::Torn(g) => write!(f, "epoch {g}, commit call 4, a write torn at byte {TORN_AT}"),
            Step::Tick(g, _) => write!(f, "epoch {g}, tick call on_tick"),
            Step::Pull(g) => write!(f, "epoch {g}, source call pull at the CHECKPOINT"),
            Step::Commit(g, call) if *call == HEADER_WRITE => write!(f, "epoch {g}, commit call {call}, the header write"),
            Step::Commit(g, call) => write!(f, "epoch {g}, commit call {call}"),
            Step::Restore(g, call) => write!(f, "epoch {g}, restore call {call}"),
            Step::After(g) => write!(f, "epoch {g}, after a restore of {RESTORE_CALLS} calls"),
        }
    }
}

/// The explicit plans of an aimed case over its stream. A step that the stream has no place for is left out, and
/// [`all_landed`] then fails.
// @spec NC-GYM-CARD-PROOF-905
pub(crate) fn plans(aimed: &Aimed, stream: &Prediction) -> Vec<Plan> {
    in_turn(aimed.steps().into_iter().filter_map(|step| step.kill(stream)))
}

/// The fields of a slot that differ from what is stated, as a check.
fn fields_held(assertion: &'static str, image: &Image, slot: u32, kind: SlotKind, stated: &[(&str, i64)]) -> Checked {
    let bytes = image.slot(slot);
    let wrong: Vec<String> = stated
        .iter()
        .filter_map(|&(name, value)| {
            let found = field(kind, name, 2).expect("a field of the slot").read(bytes);
            (found != i128::from(value)).then(|| format!("{name} must be {value}, found {found}"))
        })
        .collect();
    let failure = (!wrong.is_empty()).then(|| format!("epoch {}, slot {slot}: {}", image.header.epoch_id, wrong.join("; ")));
    Checked { assertion, failure }
}

/// Whether an image holds the values stated for its epoch; `None` for an epoch that is not aimed at.
// @spec NC-GYM-CARD-PROOF-907
pub(crate) fn values_held(aimed: &Aimed, image: &Image) -> Option<Checked> {
    let values = aimed.values.get(usize::try_from(image.header.epoch_id.checked_sub(aimed.first)?).ok()?)?;
    let stated: Vec<(&str, i64)> = FIELDS.into_iter().zip(*values).collect();
    Some(fields_held(VALUES, image, LEDGER, SlotKind::Ledger, &stated))
}

/// Whether the last image has the payment on statement 1 once.
// @spec NC-GYM-CARD-PROOF-908
pub(crate) fn statement_held(aimed: &Aimed, image: &Image) -> Checked {
    fields_held(STATEMENT, image, STATEMENT_1, SlotKind::Statement, &[("payments", 2_500), ("new_balance", 27_500), ("flags", aimed.flags)])
}

/// Whether the kills of a run are those of the list, by their evidence and not by their plans.
// @spec NC-GYM-CARD-PROOF-906, NC-GYM-CARD-PROOF-1100
pub(crate) fn all_landed(aimed: &Aimed, run: &KillRun) -> Checked {
    let mut seen = run.lives.iter().filter_map(landed).map(|(_, seen)| seen);
    let steps = aimed.steps();
    let first_wrong = steps.iter().enumerate().find_map(|(number, step)| match seen.next() {
        Some(seen) if step.seen_in(seen) => None,
        Some(seen) => Some(format!("kill {number} must be {step}, found {seen:?}")),
        None => Some(format!("kill {number} is missing: {step}")),
    });
    let failure = first_wrong.or_else(|| seen.next().map(|seen| format!("kill {} is one too many: {seen:?}", steps.len())));
    Checked { assertion: ALL_LANDED, failure }
}
