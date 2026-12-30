// lane: proof-schedule
//! From seed to plan, and from plan and evidence to the predicted survivor (`proof-design.md` §5.3). Pure:
//! nothing here starts a process or reads a file.

use super::args::KillChoice;
use super::epochs::EpochLine;
use super::life::{Evidence, Phase};
use super::parent::LifeRecord;
use super::plan::{Cut, Kill, KillClass, KillIndex, Plan, PlanTopology, Tail};
use super::ProofError;
use nc_datagen::{splitmix64_once, SplitMix64};
use std::fmt::Write;

/// What a schedule depends on besides `K` and `M`: functions of the stream alone (§5.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Timeline {
    /// The rules version of the manifest: how many operators a partition splits.
    pub rules_version: u32,
    /// The reference's `epoch` lines, one for each entry of the barrier list, in its order.
    pub epochs: Vec<EpochLine>,
    /// Ingress positions of the TICKs that pass host validation, ascending.
    pub ticks: Vec<u64>,
    /// Records of the ingress, the END_OF_STREAM record included.
    pub records: u64,
}

/// Offsets of the three files after an epoch.
#[derive(Clone, Copy, Default)]
struct Offsets {
    ingress: u64,
    egress: u64,
    dlq: u64,
}

impl Timeline {
    /// `E`.
    fn last(&self) -> u64 {
        self.epochs.len() as u64
    }
    /// The epoch id of position `g`, 0 for the state before the first commit.
    fn id(&self, g: u64) -> u64 {
        g.checked_sub(1).map_or(0, |i| self.epochs[i as usize].epoch_id)
    }
    /// The position of an epoch id in the barrier list.
    fn position(&self, epoch_id: u64) -> Option<u64> {
        self.epochs.iter().position(|e| e.epoch_id == epoch_id).map(|i| i as u64 + 1)
    }
    /// Where the files end after epoch `g`; interval `g` is what lies between those of `g - 1` and `g`.
    fn offsets(&self, g: u64) -> Offsets {
        g.checked_sub(1).map_or(Offsets::default(), |i| {
            let e = &self.epochs[i as usize];
            Offsets { ingress: e.ingress, egress: e.egress, dlq: e.dlq }
        })
    }
}

/// The eleven draws of a life, in order (§5.3; PROOF-082, PROOF-083).
// @spec NC-GYM-CARD-PROOF-082
pub fn draws(seed: u64, life: u64) -> [u64; 11] {
    let mut generator = SplitMix64::new(splitmix64_once(splitmix64_once(seed) ^ life));
    std::array::from_fn(|_| generator.next())
}

/// The plan of life `life` of `kills`, after survivor `survivor`, a position in the barrier list; `life = kills`
/// gives the finishing life. Also the class drawn, for the kill list (§5.3; PROOF-084 to PROOF-101).
pub fn plan(seed: u64, kills: u32, life: u64, survivor: u64, timeline: &Timeline) -> (Plan, KillClass) {
    plan_from_draws(&draws(seed, life), u64::from(kills).saturating_sub(life), survivor, timeline)
}

/// [`plan`] from given draws: `kills_left` counts the life being planned, and 0 gives the finishing life.
// @spec NC-GYM-CARD-PROOF-100, NC-GYM-CARD-PROOF-101, NC-GYM-CARD-PROOF-126, NC-GYM-CARD-PROOF-445, NC-GYM-CARD-PROOF-446
pub fn plan_from_draws(draws: &[u64; 11], kills_left: u64, survivor: u64, timeline: &Timeline) -> (Plan, KillClass) {
    let [d0, d1, d2, d3, d4, d5, d6, d7, d8, d9, d10] = *draws;
    let drawn = class_of(d0);
    let kill = (kills_left > 0).then(|| match timeline.last().saturating_sub(survivor) {
        0 => kill_after_the_last_epoch(d0, d2, timeline),
        left => {
            let w = (2 * left / kills_left.saturating_add(1)).clamp(left.min(2), left);
            kill_in(drawn, survivor + 1 + d1 % w, d2, d3, survivor, timeline)
        }
    });
    let topology = PlanTopology {
        partition: partition_of(d4, timeline.rules_version),
        batch: [1, 2, 3, 7, 64, 333, 4096][(d5 % 7) as usize],
        ring: [1, 2, 4, 16, 1024][(d6 % 5) as usize],
        verify: d7 % 2 == 1,
    };
    (Plan { kill, topology, tail: Tail { egress: d8 % 512, dlq: d9 % 512, fill_seed: d10 } }, drawn)
}

/// The partition `d4` selects among all of the chain of this rules version.
// @spec NC-GYM-CARD-PROOF-099, NC-GYM-CARD-PROOF-1253
fn partition_of(d4: u64, rules_version: u32) -> Vec<u64> {
    let of_three: [&[u64]; 4] = [&[3], &[2, 1], &[1, 2], &[1, 1, 1]];
    let of_four: [&[u64]; 8] = [&[4], &[3, 1], &[2, 2], &[1, 3], &[2, 1, 1], &[1, 2, 1], &[1, 1, 2], &[1, 1, 1, 1]];
    let partitions: &[&[u64]] = if rules_version >= 5 { &of_four } else { &of_three };
    partitions[(d4 % partitions.len() as u64) as usize].to_vec()
}

/// The class `d0` selects, also when the kill then becomes one of another class.
// @spec NC-GYM-CARD-PROOF-083
fn class_of(d0: u64) -> KillClass {
    match d0 % 16 {
        0..=5 => KillClass::Commit,
        6..=8 => KillClass::Restore,
        9..=10 => KillClass::Source,
        11..=12 => KillClass::Egress,
        13 => KillClass::Dlq,
        _ => KillClass::Tick,
    }
}

/// `R = 0`: only a restore and the pull of the END_OF_STREAM record are left to hit.
// @spec NC-GYM-CARD-PROOF-095
fn kill_after_the_last_epoch(d0: u64, d2: u64, timeline: &Timeline) -> Kill {
    let epoch_id = timeline.id(timeline.last());
    let (class, index) = if d0 % 2 == 0 { (KillClass::Restore, d2 % 20) } else { (KillClass::Source, timeline.records - 1) };
    Kill { class, epoch_id, index: KillIndex::At(index), cut: Cut::Whole }
}

/// The instant of a kill of the class `drawn` with the target epoch `g`; a class with nothing to hit in interval `g` becomes `source`.
// @spec NC-GYM-CARD-PROOF-084, NC-GYM-CARD-PROOF-087, NC-GYM-CARD-PROOF-088, NC-GYM-CARD-PROOF-090, NC-GYM-CARD-PROOF-091, NC-GYM-CARD-PROOF-092
// @spec NC-GYM-CARD-PROOF-093, NC-GYM-CARD-PROOF-094, NC-GYM-CARD-PROOF-482
fn kill_in(drawn: KillClass, g: u64, d2: u64, d3: u64, survivor: u64, timeline: &Timeline) -> Kill {
    let (from, to) = (timeline.offsets(g - 1), timeline.offsets(g));
    let tick_below = |position: u64| timeline.ticks.partition_point(|&t| t < position) as u64;
    let (first_tick, ticks_end) = (tick_below(from.ingress), tick_below(to.ingress));
    let at = |class, index, cut| Kill { class, epoch_id: timeline.id(g), index: KillIndex::At(index), cut };
    match drawn {
        KillClass::Commit => at(KillClass::Commit, d2 % 16, Cut::Drawn(d3)),
        KillClass::Restore => Kill { epoch_id: timeline.id(survivor), ..at(KillClass::Restore, d2 % 20, Cut::Whole) },
        KillClass::Egress if to.egress > from.egress => at(KillClass::Egress, from.egress + d2 % (to.egress - from.egress), Cut::Bytes(d3 % 128)),
        KillClass::Dlq if to.dlq > from.dlq => at(KillClass::Dlq, from.dlq + d2 % (to.dlq - from.dlq), Cut::Bytes(d3 % 128)),
        KillClass::Tick if ticks_end > first_tick => {
            at(KillClass::Tick, timeline.ticks[(first_tick + d2 % (ticks_end - first_tick)) as usize], Cut::Whole)
        }
        _ => at(KillClass::Source, from.ingress + d2 % (to.ingress - from.ingress), Cut::Whole),
    }
}

/// The three ways an epoch is committed (§5.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CommitKind {
    /// The target file did not exist.
    Creation,
    /// The first commit of a life, for `g > 2`: the calls of a creation, over an image that exists.
    Replacement,
    /// In place from the leaf cache.
    Cached,
}

impl CommitKind {
    /// The name in the kill list.
    fn name(self) -> &'static str {
        match self {
            CommitKind::Creation => "creation",
            CommitKind::Replacement => "replacement",
            CommitKind::Cached => "cached",
        }
    }
}

/// How the commit of `target` is made in a life that started from `survivor`, both positions in the barrier list (§5.3).
pub fn commit_kind(survivor: u64, target: u64) -> CommitKind {
    if target <= 2 {
        CommitKind::Creation
    } else if target == survivor + 1 {
        CommitKind::Replacement
    } else {
        CommitKind::Cached
    }
}

/// The name an evidence file gives the `sync_data` after the header write of a commit in place, the call that closes the commit.
/// The two calls have different survivors, and their numbers depend on which pages are dirty. A creation commit has one
/// `sync_data`, which keeps its name.
pub const CLOSING_SYNC: &str = "sync_header";

/// The name an evidence file gives a `write_at` at offset 0 of an image (§5.2).
const HEADER: &str = "header";

/// Bytes that a write named `call` of `length` bytes puts into the file under the drawn cut `d3`; `None` when the
/// write is whole (§5.3, *The cut*; PROOF-096, PROOF-097). The probe and the parent both resolve a cut here.
// @spec NC-GYM-CARD-PROOF-096, NC-GYM-CARD-PROOF-097
pub fn drawn_cut(d3: u64, call: &str, length: u64) -> Option<u64> {
    let modulus = if call == HEADER { 129 } else { length };
    if d3 % 2 == 0 {
        return None;
    }
    (d3 >> 1).checked_rem(modulus)
}

/// The plan as the kill list prints it: a drawn cut in bytes, and `after` for an index past the last call (§5.4;
/// PROOF-122, PROOF-483).
// @spec NC-GYM-CARD-PROOF-122, NC-GYM-CARD-PROOF-483
pub fn resolved(plan: &Plan, evidence: Option<&Evidence>) -> Plan {
    let mut plan = plan.clone();
    if let (Some(kill), Some(evidence)) = (&mut plan.kill, evidence) {
        if evidence.phase == Phase::After {
            (kill.index, kill.cut) = (KillIndex::After, Cut::Whole);
        } else if let Cut::Drawn(d3) = kill.cut {
            let torn = evidence.write.and_then(|(_, length, _)| drawn_cut(d3, &evidence.call, length));
            kill.cut = torn.map_or(Cut::Whole, Cut::Bytes);
        }
    }
    plan
}

/// The kill list: one line for each life in order, each with its LF (§5.4; PROOF-118, PROOF-120, PROOF-121, PROOF-453).
// @spec NC-GYM-CARD-PROOF-118, NC-GYM-CARD-PROOF-120, NC-GYM-CARD-PROOF-121, NC-GYM-CARD-PROOF-123, NC-GYM-CARD-PROOF-453
pub fn kill_list(lives: &[LifeRecord]) -> String {
    let mut list = String::new();
    for (j, life) in lives.iter().enumerate() {
        let _ = writeln!(list, "--kill-at {}  # life {j}: {}", life.plan, comment(life));
    }
    list
}

/// What a kill list line says of a life after its number (§5.4).
// @spec NC-GYM-CARD-PROOF-548
fn comment(life: &LifeRecord) -> String {
    let Some(kill) = &life.plan.kill else { return "finish".into() };
    let mut parts = vec![life.drawn.map_or("given".into(), |class| format!("drew {}", class.name()))];
    if kill.class == KillClass::Commit {
        parts.extend(life.commit_kind.map(|kind| kind.name().into()));
    }
    if matches!(kill.class, KillClass::Commit | KillClass::Restore) && kill.index != KillIndex::After {
        parts.extend(life.evidence.as_ref().map(|e| e.call.clone()));
    }
    parts.push(format!("survivor {}", life.survivor));
    parts.join(", ")
}

/// The most kills of a kill run, seeded or explicit (§5.4, *Limits*).
pub const MAX_KILLS: u32 = 10_000;

/// Whether a kill run can be asked for as `kill` says; a usage error when not. Looks at the request alone.
// @spec NC-GYM-CARD-PROOF-103, NC-GYM-CARD-PROOF-712, NC-GYM-CARD-PROOF-713, NC-GYM-CARD-PROOF-714
pub fn check(kill: &KillChoice) -> Result<(), ProofError> {
    let kills = match kill {
        KillChoice::Seeded { kills: 0, .. } => return Err(ProofError::usage("a kill run needs at least one kill")),
        KillChoice::Seeded { kills, .. } => *kills as usize,
        KillChoice::Plans(plans) => {
            let Some((_, before)) = plans.split_last() else { return Err(ProofError::usage("a kill run needs at least one plan")) };
            if before.iter().any(|p| p.kill.is_none()) {
                return Err(ProofError::usage("only the last plan of a kill run may be `finish`"));
            }
            plans.iter().filter(|p| p.kill.is_some()).count()
        }
    };
    if kills > MAX_KILLS as usize {
        return Err(ProofError::usage(format!("a kill run has at most {MAX_KILLS} kills, not {kills}")));
    }
    Ok(())
}

/// Explicit plans, with a finishing life after them when the last is not `finish` (§5.4; PROOF-124).
// @spec NC-GYM-CARD-PROOF-124
pub fn with_finish(mut plans: Vec<Plan>, rules_version: u32) -> Vec<Plan> {
    if plans.last().is_none_or(|p| p.kill.is_some()) {
        plans.push(Plan { kill: None, topology: PlanTopology::of(rules_version), tail: Tail::default() });
    }
    plans
}

/// The survivor of a kill that landed, a position in the barrier list: from the plan, the evidence and the
/// reference's headers, never from an image (§5.3; PROOF-438 to PROOF-444). An error when the evidence names no call of the tables.
// @spec NC-GYM-CARD-PROOF-441, NC-GYM-CARD-PROOF-442, NC-GYM-CARD-PROOF-443, NC-GYM-CARD-PROOF-444
pub fn predicted_survivor(kill: &Kill, evidence: &Evidence, before: u64, timeline: &Timeline) -> Result<u64, ProofError> {
    if kill.class == KillClass::Restore && kill.epoch_id == 0 {
        return Ok(0);
    }
    let g = timeline.position(kill.epoch_id).ok_or_else(|| ProofError::new(1, format!("no epoch has the id {}", kill.epoch_id)))?;
    match kill.class {
        KillClass::Restore => Ok(g),
        KillClass::Commit => {
            let installed = installs(evidence, before, g, timeline).ok_or_else(|| {
                let kind = commit_kind(before, g).name();
                ProofError::new(1, format!("the evidence names {:?} in the phase {:?}, no call of a {kind} commit", evidence.call, evidence.phase))
            })?;
            Ok(if installed { g } else { g - 1 })
        }
        // Past the last barrier there is only the END_OF_STREAM record, which leaves the last epoch.
        KillClass::Source if matches!(kill.index, KillIndex::At(p) if p >= timeline.offsets(g).ingress) => Ok(g),
        KillClass::Source | KillClass::Egress | KillClass::Dlq | KillClass::Tick => Ok(g - 1),
    }
}

/// Whether epoch `g` is on disk after a kill at the call the evidence names, in a life that started from `before`;
/// `None` when the commit makes no such call (§5.3, *The calls of a commit*, *The survivor of a `commit` kill*).
// @spec NC-GYM-CARD-PROOF-098, NC-GYM-CARD-PROOF-438, NC-GYM-CARD-PROOF-439, NC-GYM-CARD-PROOF-440
fn installs(evidence: &Evidence, before: u64, g: u64, timeline: &Timeline) -> Option<bool> {
    match evidence.phase {
        Phase::After => return Some(true),
        Phase::Commit => {}
        _ => return None,
    }
    let kind = commit_kind(before, g);
    match (kind, evidence.call.as_str()) {
        (_, "sync" | "exists" | "open" | "write_at" | "sync_data") => Some(false),
        (CommitKind::Creation | CommitKind::Replacement, "set_len" | HEADER) => Some(false),
        (CommitKind::Creation | CommitKind::Replacement, "rename" | "sync_dir") => Some(true),
        (CommitKind::Cached, "start_writeback") => Some(false),
        (CommitKind::Cached, CLOSING_SYNC) => Some(true),
        (CommitKind::Cached, HEADER) => {
            let (_, _, written) = evidence.write?;
            // The file held the epoch two back.
            let old = timeline.epochs[g as usize - 3].header;
            let new = &timeline.epochs[g as usize - 1].header;
            let kept = written.min(128) as usize..;
            Some(new[kept.clone()] == old[kept])
        }
        _ => None,
    }
}

/// The garbage for egress and for the DLQ (§5.3, *Garbage tail*).
// @spec NC-GYM-CARD-PROOF-101
pub fn tail_bytes(tail: &super::plan::Tail) -> (Vec<u8>, Vec<u8>) {
    let mut generator = SplitMix64::new(tail.fill_seed);
    let mut stream = std::iter::repeat_with(|| generator.next().to_le_bytes()).flatten();
    let egress = stream.by_ref().take(tail.egress as usize).collect();
    let dlq = stream.take(tail.dlq as usize).collect();
    (egress, dlq)
}
