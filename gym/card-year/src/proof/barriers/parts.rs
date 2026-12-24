// lane: proof-barriers
//! The parts of the suite and what is asked of them together (`proof-design.md` §5.6): the streams of rules version 1
//! and those of version 2 in one stage, and a selection of both in every other partition.

use super::situations::{epoch_of, wanted, Situation};
use super::*;

/// The partitions other than the default one.
pub(crate) const PARTITIONS: [&[u64]; 3] = [&[2, 1], &[1, 2], &[1, 1, 1]];

/// The assertion that a life ran in the partition of its case (PROOF-1108).
pub const PARTITION: &str = "each life ran in the partition of its case";
/// The assertion that some recovery started from the attacked image (PROOF-893).
pub const LOADED: &str = "a recovery started from the attacked image";
/// The assertion that every restore call was killed over an uncredited payment (PROOF-1105).
pub const RESTORED: &str = "every restore call was killed over an uncredited payment";
/// Begins the name of the assertion with a floor for each rules version and partition (PROOF-899).
pub const ALL_LANDED: &str = "every kill landed";

/// The streams of rules version 2.
pub(super) const PAID_STREAMS: [&str; 5] = ["P2", "P21", "calendar", "payments", "hostile-payments"];
/// Those with an uncredited payment in an image.
const UNCREDITED: [&str; 2] = ["P2", "P21"];
/// What follows a case id before a partition.
const SUFFIX: &str = "-partition";
/// The extra length at which a header is torn in the other partitions: inside its 128 bytes (PROOF-896).
const HEADER_CUT: u64 = 64;

/// A part of the suite. Its cases share streams, a partition and the rules by which they are chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    /// Rules version 1 in one stage.
    Base,
    /// Rules version 2 in one stage.
    Payments,
    /// Streams of both versions in this partition.
    Partition(&'static [u64]),
}

fn joined(sizes: &[u64]) -> String {
    sizes.iter().map(u64::to_string).collect::<Vec<_>>().join(",")
}

impl Part {
    const ALL: [Part; 5] = [Part::Base, Part::Payments, Part::Partition(PARTITIONS[0]), Part::Partition(PARTITIONS[1]), Part::Partition(PARTITIONS[2])];

    /// The stage sizes its lives are told.
    pub(super) fn sizes(self) -> &'static [u64] {
        match self {
            Part::Base | Part::Payments => &[3],
            Part::Partition(sizes) => sizes,
        }
    }
    /// The topology its lives are told: the default one but for the partition.
    pub(super) fn topology(self) -> PlanTopology {
        PlanTopology { partition: self.sizes().to_vec(), ..PlanTopology::default() }
    }
    /// What stands behind the name of an attack or a case.
    pub(super) fn suffix(self) -> String {
        match self {
            Part::Base | Part::Payments => String::new(),
            Part::Partition(sizes) => format!("{SUFFIX}{}", joined(sizes)),
        }
    }
    /// The name of a part that is missing.
    fn name(self) -> String {
        match self {
            Part::Base => "rules version 1 in the partition 3".into(),
            Part::Payments => "rules version 2 in the partition 3".into(),
            Part::Partition(sizes) => format!("partition {}", joined(sizes)),
        }
    }
    /// The id `--case` takes for a case of this part.
    // @spec NC-GYM-CARD-PROOF-897
    pub(crate) fn id(self, case: &Case) -> String {
        case.id() + &self.suffix()
    }
    /// The part and the case of an id, `None` for any other text.
    // @spec NC-GYM-CARD-PROOF-897
    pub(super) fn parse(id: &str) -> Option<(Part, Case)> {
        for sizes in PARTITIONS {
            let part = Part::Partition(sizes);
            if let Some(id) = id.strip_suffix(&part.suffix()) {
                // The lives that only count the calls of a restore run in the partition 3.
                return Case::parse(id).filter(|case| matches!(case, Case::Chain { .. })).map(|case| (part, case));
            }
        }
        let case = Case::parse(id)?;
        match (&case, PAID_STREAMS.contains(&case.stream())) {
            (Case::Restore { .. }, true) => None,
            (_, true) => Some((Part::Payments, case)),
            (_, false) => Some((Part::Base, case)),
        }
    }
    /// The numbers of bytes at which a write is torn (PROOF-154 to PROOF-156, PROOF-896).
    // @spec NC-GYM-CARD-PROOF-156, NC-GYM-CARD-PROOF-896
    pub(super) fn cuts(self, call: &str, length: u64, scale: Scale) -> Vec<u64> {
        match self {
            Part::Base => cuts(call, length, scale),
            Part::Payments => cuts(call, length, Scale::Fast),
            Part::Partition(_) => {
                let more = Some(HEADER_CUT).filter(|&c| call == HEADER && c < length);
                cuts("", length, scale).into_iter().chain(more).collect::<BTreeSet<_>>().into_iter().collect()
            }
        }
    }
    /// The same from the lines, for the judge, apart from [`Part::cuts`].
    // @spec NC-GYM-CARD-PROOF-830
    pub(super) fn tears_due(self, call: &str, length: u64, scale: Scale) -> Vec<u64> {
        let header = call == HEADER;
        match self {
            Part::Base => tears_due(call, length, scale),
            Part::Payments if header => (0..=16).map(|n| 8 * n).chain([1, length / 2, length - 1]).collect(),
            Part::Partition(_) if header => vec![1, 64, length / 2, length - 1],
            Part::Payments | Part::Partition(_) => tears_due("write_at", length, scale),
        }
    }
    /// The epochs of a stream that this part attacks, positions; `short` and `hostile-short` as the lines name them.
    // @spec NC-GYM-CARD-PROOF-890, NC-GYM-CARD-PROOF-891, NC-GYM-CARD-PROOF-894, NC-GYM-CARD-PROOF-895
    fn epochs(self, scale: Scale, stream: &'static str, facts: &Facts, having: &Having) -> BTreeSet<u64> {
        let last = facts.timeline.epochs.len() as u64;
        // What `fast` attacks in one stage is what the larger scales attack in the others.
        let scale = if self == Part::Payments { scale } else { Scale::Fast };
        let of = wanted(scale).iter().filter(|(s, _)| *s == stream).flat_map(|(_, situations)| *situations);
        let paid = of.filter_map(|situation| epoch_of(having.get(stream)?.get(situation)?, last));
        match (self, stream) {
            (Part::Partition(_), SHORT | HOSTILE_SHORT) => attacks(scale, stream, last, facts.named(stream)).iter().map(|a| a.epoch).collect(),
            _ => paid.collect(),
        }
    }
    /// The streams of this part.
    fn streams(self, scale: Scale) -> Vec<&'static str> {
        match self {
            Part::Base => streams(scale).to_vec(),
            Part::Payments => PAID_STREAMS.to_vec(),
            Part::Partition(_) if scale == Scale::Fast => [&[SHORT, HOSTILE_SHORT], &UNCREDITED[..]].concat(),
            Part::Partition(_) => [&[SHORT, HOSTILE_SHORT], &PAID_STREAMS[..]].concat(),
        }
    }
    fn plan(self, scale: Scale, facts: &BTreeMap<&'static str, Facts>, having: &Having) -> Vec<(&'static str, Attack)> {
        let mut plan = Vec::new();
        for (&stream, facts) in facts {
            let mut epochs = self.epochs(scale, stream, facts, having);
            if (scale, stream) == (Scale::Fast, SHORT) {
                epochs.retain(|&g| g == 1);
            }
            plan.extend(epochs.into_iter().flat_map(|epoch| starts(epoch).map(move |from| (stream, Attack { epoch, from }))));
        }
        plan
    }
}

/// The epochs of each stream of rules version 2 that have each situation, positions.
type Having = BTreeMap<&'static str, BTreeMap<Situation, BTreeSet<u64>>>;

/// The situations of the streams. An error when one lacks an epoch for a situation of its row.
// @spec NC-GYM-CARD-PROOF-892
fn having<T: Target>(target: &T, scale: Scale, facts: &BTreeMap<&'static str, Facts>) -> Result<Having, ProofError> {
    let found = target.run_all(PAID_STREAMS.to_vec(), |s| Ok((s, target.situations(s)?))).into_iter().collect::<Result<Having, ProofError>>()?;
    for &(stream, situations) in wanted(scale) {
        for situation in situations {
            let last = facts[stream].timeline.epochs.len() as u64;
            if found[stream].get(situation).and_then(|at| epoch_of(at, last)).is_none() {
                let why = format!("the stream `{stream}` lacks an epoch to attack: none above 2 and before its last has the situation `{}`", situation.name());
                return Err(ProofError::new(1, why));
            }
        }
    }
    Ok(found)
}

/// Runs every part of the suite.
pub(crate) fn run_parts<T: Target>(target: &T, scale: Scale) -> Result<Vec<Run>, ProofError> {
    let all: Vec<&'static str> = streams(scale).iter().copied().chain(PAID_STREAMS).collect();
    let facts = target.run_all(all, |s| Ok((s, target.facts(s)?))).into_iter().collect::<Result<BTreeMap<_, _>, ProofError>>()?;
    let having = having(target, scale, &facts)?;
    let of = |part: Part| -> BTreeMap<&'static str, Facts> { part.streams(scale).into_iter().map(|s| (s, facts[s].clone())).collect() };
    let (run, calls) = base(target, scale, of(Part::Base))?;
    let mut prepared: BTreeSet<(&'static str, u64)> = run.results.iter().filter_map(|r| Some((r.case.stream(), position(&facts[r.case.stream()].timeline, r.case.from())?))).collect();
    let mut runs = vec![run];
    for part in &Part::ALL[1..] {
        let attacker = Attacker { target, facts: of(*part), part: *part };
        let plan = part.plan(scale, &attacker.facts, &having);
        // The parts share the prepared directories, of which every case has a copy.
        let bases: BTreeSet<(&'static str, u64)> = plan.iter().map(|&(s, a)| (s, a.from)).filter(|b| !prepared.contains(b)).collect();
        attacker.prepare(&bases)?;
        prepared.extend(bases);
        let (planned, results) = attacker.chains(plan, scale, &calls, |whole| {
            let uncredited = having.get(whole.case.stream()).and_then(|h| h.get(&Situation::UncreditedPayment));
            restores(*part, whole, &attacker, uncredited, calls[2])
        });
        runs.push(Run {
            scale,
            part: *part,
            situations: having.iter().filter(|(s, _)| attacker.facts.contains_key(*s)).map(|(s, h)| (*s, h.clone())).collect(),
            planned,
            results,
            facts: attacker.facts,
            restore_calls: calls[2],
            single_case: false,
        });
    }
    Ok(runs)
}

/// Pairs the kill past the end of the commit of an uncredited payment, from the epoch before it, with every restore
/// call but the one it already had.
// @spec NC-GYM-CARD-PROOF-1105
fn restores<T: Target>(part: Part, whole: &CaseResult, attacker: &Attacker<T>, uncredited: Option<&BTreeSet<u64>>, calls: Option<u64>) -> Vec<Case> {
    let Case::Chain { stream, epoch, from, restore: had, .. } = whole.case else { return Vec::new() };
    let after = whole.kills.first().is_some_and(|k| k.evidence.phase == Phase::After);
    if part != Part::Payments || !UNCREDITED.contains(&stream) || !after {
        return Vec::new();
    }
    let at = |id| attacker.position(stream, id).unwrap_or(0);
    let target = uncredited.and_then(|having| epoch_of(having, attacker.timeline(stream).epochs.len() as u64));
    if target != Some(at(epoch)) || at(from) + 1 != at(epoch) {
        return Vec::new();
    }
    (0..calls.unwrap_or(0)).map(Some).filter(|r| *r != had).map(|r| whole.case.with_restore(r)).collect()
}

/// Whether the lines ask a part for an attack on the epoch at position `g`, apart from [`Part::plan`].
// @spec NC-GYM-CARD-PROOF-781
fn demanded_of(run: &Run, stream: &str, g: u64) -> bool {
    let facts = &run.facts[stream];
    let last = facts.timeline.epochs.len() as u64;
    let wide = run.scale > Scale::Fast;
    let has = |situations: &[Situation]| {
        let of = |s: &Situation| run.situations.get(stream).and_then(|h| h.get(s));
        situations.iter().filter_map(of).any(|at| at.contains(&g) && 2 < g && g < last && at.range(g + 1..last).next().is_none())
    };
    use Situation::*;
    let first_column = match stream {
        "P2" | "P21" => has(&[UncreditedPayment]),
        "calendar" => has(&[FailedDueTest, PassedDueTest]),
        "payments" => has(&[PercentageMinimum]),
        "hostile-payments" => has(&[IntoCredit]),
        _ => false,
    };
    match (run.part, stream) {
        (Part::Partition(_), SHORT) => g == 1 || wide && (g <= 3 || Some(g) == facts.first_statement || g == last),
        (Part::Partition(_), HOSTILE_SHORT) => Some(g) == facts.with_dead_letters(),
        (Part::Partition(_), _) => first_column && (wide || UNCREDITED.contains(&stream)),
        (_, "P2") => first_column || wide && has(&[FailedDueTest]),
        (_, "P21") => first_column || wide && has(&[FailedDueTest, PassedDueTest]),
        (_, "payments" | "hostile-payments") => first_column || wide && has(&[FailedDueTest, PassedDueTest, PercentageMinimum, IntoCredit]),
        _ => first_column,
    }
}

/// The attacks that the lines ask a part other than the first for, by epoch ids, and what is missing for them.
pub(super) fn attacks_due(run: &Run) -> (BTreeSet<(&'static str, u64, u64)>, Vec<String>) {
    let (mut due, mut failures) = (BTreeSet::new(), Vec::new());
    for stream in run.part.streams(run.scale) {
        let Some(facts) = run.facts.get(stream) else {
            failures.push(format!("{stream}{}: the scale asks for this stream, and it was not attacked", run.part.suffix()));
            continue;
        };
        let ids: Vec<u64> = [0].into_iter().chain(facts.timeline.epochs.iter().map(|e| e.epoch_id)).collect();
        for g in (1..ids.len()).filter(|&g| demanded_of(run, stream, g as u64)) {
            due.insert((stream, ids[g], ids[g - 1]));
            if g > 2 {
                due.insert((stream, ids[g], ids[g - 2]));
            }
        }
    }
    (due, failures)
}

/// A demand on the results of a part: its assertion, and why it is not met.
pub(super) struct Demand {
    pub assertion: &'static str,
    pub failure: Option<String>,
}

/// What a part other than the first owes over its images with payments: a recovery from each, and a kill at every
/// restore call over an uncredited one.
// @spec NC-GYM-CARD-PROOF-893, NC-GYM-CARD-PROOF-1105
pub(super) fn demands(run: &Run) -> Vec<Demand> {
    let mut demands = Vec::new();
    if run.single_case || run.part == Part::Base {
        return demands;
    }
    let scale = if run.part == Part::Payments { run.scale } else { Scale::Fast };
    let streams = run.part.streams(run.scale);
    for &(stream, situations) in wanted(scale).iter().filter(|(s, _)| streams.contains(s)) {
        let Some(facts) = run.facts.get(stream) else { continue };
        let last = facts.timeline.epochs.len() as u64;
        for situation in situations {
            let at = run.situations.get(stream).and_then(|h| epoch_of(h.get(situation)?, last));
            let epoch = at.and_then(|g| facts.timeline.epochs.get(g as usize - 1));
            // By the offset at which the last life says it resumed, and not by the survivor predicted.
            let of_epoch = |r: &&CaseResult| matches!(r.case, Case::Chain { stream: s, epoch: e, .. } if s == stream && Some(e) == epoch.map(|l| l.epoch_id));
            let loaded = run.results.iter().filter(of_epoch).any(|r| r.finished_from.is_some() && r.finished_from == epoch.map(|e| e.ingress));
            let name = format!("{stream}{}: {}", run.part.suffix(), situation.name());
            demands.push(Demand { assertion: LOADED, failure: (!loaded).then(|| format!("{LOADED}: no case of {name}")) });
            if run.part != Part::Payments || *situation != Situation::UncreditedPayment {
                continue;
            }
            let Some(calls) = run.restore_calls else {
                demands.push(Demand { assertion: RESTORED, failure: Some(format!("{RESTORED}: {name}: how many calls a restore makes was not learned")) });
                continue;
            };
            let killed: BTreeSet<u64> = run
                .results
                .iter()
                .filter(|r| r.case.stream() == stream)
                .filter_map(|r| match &r.kills[..] {
                    [first, second] if at.is_some() && first.survivor == at && second.evidence.phase == Phase::Restore => Some(second.evidence.ordinal),
                    _ => None,
                })
                .collect();
            demands.extend((0..calls).map(|call| Demand {
                assertion: RESTORED,
                failure: (!killed.contains(&call)).then(|| format!("{RESTORED}: {name}: restore call {call} of {calls} was never killed")),
            }));
        }
    }
    demands
}

/// Why a case fails for the partition its lives named.
// @spec NC-GYM-CARD-PROOF-1108
pub(super) fn partition_fault(result: &CaseResult, part: Part) -> Option<String> {
    let wrong = result.partitions.iter().zip(1..).find(|(found, _)| found.as_deref() != Some(part.sizes()));
    wrong.map(|(found, life)| {
        let found = found.as_ref().map_or("no topology".into(), |sizes| format!("the partition {}", joined(sizes)));
        format!("{PARTITION}: it is {}, and life {life} named {found}", joined(part.sizes()))
    })
}

/// The topology that a life named on standard error. `None` when it named none, named two or the line cannot be read.
// @spec NC-GYM-CARD-PROOF-1108
pub(super) fn topology_of(stderr: &str) -> Option<PlanTopology> {
    let mut named = stderr.lines().filter_map(|line| line.strip_prefix("topology "));
    let (Some(text), None) = (named.next(), named.next()) else { return None };
    let plan = Plan::parse(&format!("finish@{text}+0,0,0x0000000000000000")).ok()?;
    (plan.tail == Tail::default()).then_some(plan.topology)
}

/// The kinds of kill counted for each group, in the order they are printed.
const KINDS: [&str; 4] = ["whole kills", "torn writes", "torn headers", "kills during a restore"];

#[derive(Clone, Copy, Default)]
struct Group {
    /// Cases whose planned kills all landed.
    cases: u64,
    planned: [u64; 4],
    landed: [u64; 4],
}

/// The groups of the report. The order is that of the design: versions, then partitions.
fn groups(runs: &[Run]) -> Vec<(String, Group)> {
    let version = |case: &Case| usize::from(PAID_STREAMS.contains(&case.stream()));
    let partition = |sizes: &[u64]| if sizes == [3] { Some(2) } else { PARTITIONS.iter().position(|p| *p == sizes).map(|p| 3 + p) };
    let mut groups = [Group::default(); 6];
    for run in runs {
        let headers: BTreeSet<(&str, u64, u64, u64)> = run
            .results
            .iter()
            .filter(|r| r.kills.first().is_some_and(|k| k.evidence.call == HEADER))
            .filter_map(|r| if let Case::Chain { stream, epoch, from, call, .. } = r.case { Some((stream, epoch, from, call)) } else { None })
            .collect();
        let kinds = |case: &Case| match case {
            Case::Restore { .. } => vec![3],
            Case::Chain { cut: None, .. } => vec![0, 3],
            Case::Chain { stream, epoch, from, call, .. } => vec![if headers.contains(&(*stream, *epoch, *from, *call)) { 2 } else { 1 }, 3],
        };
        for case in &run.planned {
            for kind in kinds(case) {
                for group in [Some(version(case)), partition(run.part.sizes())].into_iter().flatten() {
                    groups[group].planned[kind] += 1;
                }
            }
        }
        for result in &run.results {
            let seen = |life: usize| result.partitions.get(life).and_then(|p| partition(p.as_deref()?));
            let kills = result.kills.iter().zip(kinds(&result.case)).zip(0..);
            for (kind, life) in kills.filter(|((kill, _), _)| kill.survivor.is_some()).map(|((_, kind), life)| (kind, life)) {
                for group in [Some(version(&result.case)), seen(life)].into_iter().flatten() {
                    groups[group].landed[kind] += 1;
                }
            }
            if result.landed() == result.case.kills() {
                groups[version(&result.case)].cases += 1;
                let all = (0..=result.case.kills() as usize).map(seen).collect::<BTreeSet<_>>();
                if let (1, Some(&Some(group))) = (all.len(), all.first()) {
                    groups[group].cases += 1;
                }
            }
        }
    }
    let names = ["rules version 1".into(), "rules version 2".into(), "partition 3".into()].into_iter().chain(PARTITIONS.map(|p| format!("partition {}", joined(p))));
    names.zip(groups).collect()
}

/// The report over all parts, with the counts and floors by rules version and by partition.
// @spec NC-GYM-CARD-PROOF-898, NC-GYM-CARD-PROOF-899
pub(crate) fn whole(runs: &[Run]) -> SuiteReport {
    let scale = runs.first().map_or(Scale::Fast, |r| r.scale);
    let single = runs.iter().any(|r| r.single_case);
    let mut whole = SuiteReport::new(Suite::Barriers, scale);
    for run in runs {
        whole.merge(report(run));
        for result in &run.results {
            let count = whole.count(PARTITION);
            count.evaluated += 1;
            count.floor += 1;
            count.failed += u64::from(partition_fault(result, run.part).is_some());
        }
        for demand in demands(run) {
            let count = whole.count(demand.assertion);
            count.evaluated += 1;
            count.floor += 1;
            count.failed += u64::from(demand.failure.is_some());
        }
    }
    if !single {
        for part in Part::ALL.into_iter().filter(|p| runs.iter().all(|r| r.part != *p)) {
            whole.failures.push(format!("{}: the suite did not run this part", part.name()));
        }
    }
    for (name, group) in groups(runs) {
        if single && group.planned == [0; 4] {
            continue;
        }
        let counts = (0..4).map(|n| format!("{} {} planned, {} landed", KINDS[n], group.planned[n], group.landed[n])).collect::<Vec<_>>();
        whole.notes.push(format!("{name}: {}", counts.join("; ")));
        let least = floor(&name, scale).unwrap_or(1);
        let assertion = format!("{ALL_LANDED}, {name}");
        if !single && group.cases < least {
            whole.failures.push(format!("{assertion}: in {} cases, and the floor is {least}", group.cases));
        }
        *whole.count(&assertion) = AssertionCount { evaluated: group.cases, failed: 0, floor: least };
    }
    whole
}

/// The least number of cases whose kills all landed, for `rules version <n>` and `partition <sizes>`; `None` for any
/// other group. Half of the cases that the suite counted over real processes at `fast` and at `release`. `long` runs
/// every case of `release`, which bounds it from below.
// @spec NC-GYM-CARD-PROOF-899
pub(crate) fn floor(group: &str, scale: Scale) -> Option<u64> {
    let (fast, release) = match group {
        "rules version 1" => (318, 1752),
        "rules version 2" => (350, 866),
        "partition 3" => (425, 1874),
        "partition 2,1" | "partition 1,2" | "partition 1,1,1" => (81, 248),
        _ => return None,
    };
    Some(if scale == Scale::Fast { fast } else { release })
}

/// Runs the suite over a target, or the one case `case`, and reports it.
pub fn attack<T: Target>(target: &T, scale: Scale, case: Option<&str>) -> Result<SuiteReport, ProofError> {
    Ok(whole(&match case {
        Some(id) => vec![single(target, scale, id)?],
        None => run_parts(target, scale)?,
    }))
}
