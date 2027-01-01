#!/usr/bin/env python3
"""code.py ROOT : the code of P5c, as replacements over the commit of the failing tests."""
import sys,subprocess
R=sys.argv[1]+'/gym/card-year/'
def sub(p,prs):
    s=open(R+p).read()
    for a,b in prs:
        assert s.count(a)==1,(p,a,s.count(a)); s=s.replace(a,b)
    open(R+p,'w').write(s)
sub('src/proof/matrix.rs',[
('''/// Every composition of the three operators.
const PARTITIONS: [&[usize]; 4] = [&[3], &[2, 1], &[1, 2], &[1, 1, 1]];

/// The partitions that also run as processes over real files, for a stream of this rules version (PROOF-173).
// @spec NC-GYM-CARD-PROOF-173
pub fn process_partitions(_rules_version: u32) -> Vec<&'static [usize]> {
    vec![&[3], &[2, 1], &[1, 1, 1]]
}

/// The cells of one stream of this rules version at a scale (PROOF-165, PROOF-166). At `fast` two of the four default cells equal
/// a cell of the product under the engine's present defaults, and run all the same.
// @spec NC-GYM-CARD-PROOF-165, NC-GYM-CARD-PROOF-166
pub fn cells(scale: Scale, _rules_version: u32) -> Vec<Cell> {
''','''/// The partitions of the matrix over the streams of one number of operators.
struct Partitions {
    /// Every composition of the operators. The first is one stage of them all.
    all: &'static [&'static [usize]],
    /// Those of the product at `fast`: two stages, and a stage for each operator.
    corners: [&'static [usize]; 2],
}

/// Below rules version 5 a chain has three operators.
const OF_THREE: Partitions = Partitions { all: &[&[3], &[2, 1], &[1, 2], &[1, 1, 1]], corners: [&[2, 1], &[1, 1, 1]] };
/// From rules version 5 on it has four.
const OF_FOUR: Partitions = Partitions {
    all: &[&[4], &[3, 1], &[2, 2], &[1, 3], &[2, 1, 1], &[1, 2, 1], &[1, 1, 2], &[1, 1, 1, 1]],
    corners: [&[3, 1], &[1, 1, 1, 1]],
};

const fn partitions(rules_version: u32) -> Partitions {
    if rules_version >= 5 { OF_FOUR } else { OF_THREE }
}

/// The partitions that also run as processes over real files, for a stream of this rules version (PROOF-173, PROOF-1258).
// @spec NC-GYM-CARD-PROOF-173, NC-GYM-CARD-PROOF-1258
pub fn process_partitions(rules_version: u32) -> Vec<&'static [usize]> {
    let Partitions { all, corners } = partitions(rules_version);
    [&all[..1], &corners].concat()
}

/// The cells of one stream of this rules version at a scale (PROOF-165, PROOF-166, PROOF-1254, PROOF-1255). At `fast` two of the
/// default cells equal a cell of the product under the engine's present defaults, and run all the same.
// @spec NC-GYM-CARD-PROOF-165, NC-GYM-CARD-PROOF-166, NC-GYM-CARD-PROOF-1254, NC-GYM-CARD-PROOF-1255
pub fn cells(scale: Scale, rules_version: u32) -> Vec<Cell> {
    let Partitions { all, corners } = partitions(rules_version);
'''),
('''        product(&[&[2, 1], &[1, 1, 1]], &[1, 4096], &[1, 1024]);
        cells.extend(PARTITIONS.map(|partition|''','''        product(&corners, &[1, 4096], &[1, 1024]);
        cells.extend(all.iter().map(|&partition|'''),
('Cell { partition: &[3], batch_size: None','Cell { partition: all[0], batch_size: None'),
('product(&PARTITIONS, ','product(all, '),
('PROOF-1090, PROOF-1228).\n','PROOF-1090, PROOF-1228, PROOF-1268).\n'),
('NC-GYM-CARD-PROOF-1090, NC-GYM-CARD-PROOF-1228\npub fn','NC-GYM-CARD-PROOF-1090, NC-GYM-CARD-PROOF-1228, NC-GYM-CARD-PROOF-1268\npub fn'),
('    streams.push("hostile-payments");','    streams.extend(["hostile-payments", "limits"]);'),
('''matrix has (PROOF-167).
// @spec NC-GYM-CARD-PROOF-167
''','''matrix has (PROOF-167, PROOF-1256).
// @spec NC-GYM-CARD-PROOF-167, NC-GYM-CARD-PROOF-1256
'''),
('''    let required = if scale == Scale::Fast { 21 } else { 60 };
''','''    let required = match (scale, rules_version(stream)) {
        (Scale::Fast, ..=4) => 21,
        (_, ..=4) => 60,
        (Scale::Fast, _) => 25,
        _ => 132,
    };
'''),
('''    /// A separate run with the partition `3` and default settings, which is no cell (PROOF-169).''','''    /// A separate run with all operators in one stage and default settings, which is no cell (PROOF-169, PROOF-1257).'''),
('''/// The topology of the separate run over a stream of this rules version: every operator in one stage, and the engine's defaults.
fn separate_topology(_rules_version: u32) -> Topology {
    Topology { partition: Some(vec![3]), ''','''/// The topology of the separate run over a stream of this rules version: every operator in one stage, and the engine's defaults.
// @spec NC-GYM-CARD-PROOF-169, NC-GYM-CARD-PROOF-1257
fn separate_topology(rules_version: u32) -> Topology {
    Topology { partition: Some(partitions(rules_version).all[0].to_vec()), '''),
])
p='src/proof/determinism.rs'; s=open(R+p).read()
a='"golden", "fees", "expiry"'; assert s.count(a)==1; s=s.replace(a,a+', "limits"')
i=s.index('pub fn streams('); h=s[:i]; k=h.rindex('NC-GYM-CARD-PROOF-1229'); h=h[:k]+'NC-GYM-CARD-PROOF-1229, NC-GYM-CARD-PROOF-1269'+h[k+22:]
j=h.rindex('/// '); open(R+p,'w').write(h+s[i:])
sub('src/proof/parent.rs',[
('the aimed ones (PROOF-623, PROOF-725, PROOF-1087, PROOF-1235)','the aimed ones (PROOF-623, PROOF-725, PROOF-1087, PROOF-1235, PROOF-1293)'),
('went on (PROOF-725, PROOF-1086, PROOF-1223)','went on (PROOF-725, PROOF-1086, PROOF-1223, PROOF-1291)'),
('''both holds of L26 expired and none held";
''','''both holds of L26 expired and none held";
    /// The killed run of Y1 ends with its limit, with the one request counted after the close and with the number after the last
    /// one tested (PROOF-1295).
    pub const LIMITS: &str = "the killed run ends with the limit, the count and the next number of Y1";
'''),
])
sub('src/proof/scale.rs',[
('''    pub expiry_kill_seeds: u32,
''','''    pub expiry_kill_seeds: u32,
    /// Seeded schedules over `limits` (PROOF-1267).
    pub limits_kill_seeds: u32,
'''),
('        expiry_kill_seeds: 0,\n','        expiry_kill_seeds: 0,\n        limits_kill_seeds: 0,\n'),
('        expiry_kill_seeds: 3,\n','        expiry_kill_seeds: 3,\n        limits_kill_seeds: 3,\n'),
])
sub('src/proof/mutants.rs',[
('[&str; 35]','[&str; 37]'),
('    "card.network",\n    "card.issuer",\n','    "card.network",\n    "card.limit",\n    "card.issuer",\n'),
('    "report-late-fee",\n','    "report-late-fee",\n    "applied-version",\n'),
('the case without a restart, where only a restart shows the defect (PROOF-1096, PROOF-1190)','the case without a restart, where only a restart shows the defect (PROOF-1096, PROOF-1190, PROOF-1313)'),
])
sub('src/proof/kills.rs',[
('use super::compare::payments::expiry::expiry_stream;\n','use super::compare::payments::expiry::expiry_stream;\nuse super::compare::payments::limit::limit_stream;\n'),
('use crate::wire::{self, state, SlotKind};\n','use crate::ops::chain::chain_len;\nuse crate::wire::{self, state, SlotKind, DAY_NS};\n'),
('use crate::world::WorldParams;\n','use crate::world::WorldParams;\nuse nanocrick::abi::status;\nuse nanocrick::WireRecord;\n'),
('''    /// The explicit plans of [`expiry_plans`].
    Expiries,
''','''    /// The explicit plans of [`expiry_plans`].
    Expiries,
    /// The explicit plans of [`limit_plans`].
    Limits,
'''),
('Schedule::Fees | Schedule::Expiries => format!','Schedule::Fees | Schedule::Expiries | Schedule::Limits => format!'),
('''/// The last is the one stream of rules version 4 with seeds, and the three before it are those of version 2. [`FEES`], the
/// stream of version 3, and [`EXPIRIES`] run under explicit plans alone.
''','''/// The last is the one stream of rules version 5 with seeds, the one before it that of version 4, and the three before these are
/// those of version 2. [`FEES`], the stream of version 3, [`EXPIRIES`] and [`LIMITS`] run under explicit plans alone.
'''),
('const FIRST_SEEDS: [(&str, u64); 9]','const FIRST_SEEDS: [(&str, u64); 10]'),
('    ("expiry", 816),\n','    ("expiry", 816),\n    ("limits", 916),\n'),
('''/// Every case of a scale (''','''/// The limit case with kills around a count and around its reset (`proof-design.md` §9.6, `Y1-aimed`).
const LIMITS: &str = "Y1";
/// The barriers that commit the two aimed TICKs of Y1: of 9 February 2028, behind the request counted on the 8th, and of
/// 11 February, whose step closes the cycle.
const COUNTED: u64 = 40;
const CLOSED: u64 = 42;
/// What AUTH slot 1 holds at the last barrier of Y1: the limit, the one request counted after the close, and the number after
/// the last one tested (PROOF-1295).
const LAST_OF_Y1: [LastValue; 3] = [(SlotKind::Auth, 1, "request_limit", 2), (SlotKind::Auth, 1, "cycle_requests", 1), (SlotKind::Auth, 1, "limit_next", 7)];

/// Every case of a scale ('''),
('''/// PROOF-1086, PROOF-1223, PROOF-1227).
''','''/// PROOF-1086, PROOF-1223, PROOF-1227, PROOF-1267, PROOF-1291).
'''),
('NC-GYM-CARD-PROOF-1223, NC-GYM-CARD-PROOF-1227\npub(crate) fn cases','NC-GYM-CARD-PROOF-1223, NC-GYM-CARD-PROOF-1227, NC-GYM-CARD-PROOF-1267, NC-GYM-CARD-PROOF-1291\npub(crate) fn cases'),
('hostile_payments, year, expiry] = FIRST','hostile_payments, year, expiry, limits] = FIRST'),
('        (expiry, n.expiry_kill_seeds, n.kills_per_run),\n','        (expiry, n.expiry_kill_seeds, n.kills_per_run),\n        (limits, n.limits_kill_seeds, n.kills_per_run),\n'),
('(EXPIRIES, Schedule::Expiries)] {','(EXPIRIES, Schedule::Expiries), (LIMITS, Schedule::Limits)] {'),
('first: &Barrier, _rules_version: u32','first: &Barrier, rules_version: u32'),
('''    // Calls 0 and 1 of a commit are the syncs of the two sinks.
    Some(vec![plan(KillClass::Source, first.position / 2, vec![3]), plan(KillClass::Commit, 2, vec![1, 1, 1])])''','''    // One stage of all operators, and a stage for each.
    let operators = chain_len(rules_version);
    // Calls 0 and 1 of a commit are the syncs of the two sinks.
    Some(vec![plan(KillClass::Source, first.position / 2, vec![operators as u64]), plan(KillClass::Commit, 2, vec![1; operators])])'''),
('''    vec![one_at_a_time(Kill { class: KillClass::Commit, epoch_id: STOPPED_AT, index: KillIndex::After, cut: Cut::Whole })]
}

/// A plan under which records are pulled one at a time, so the pull after a CHECKPOINT is the first thing after its commit.
fn one_at_a_time(kill: Kill) -> Plan {
    Plan {
        kill: Some(kill),
        topology: PlanTopology { partition: vec![2, 1],''','''    vec![one_at_a_time(Kill { class: KillClass::Commit, epoch_id: STOPPED_AT, index: KillIndex::After, cut: Cut::Whole }, 2)]
}

/// A plan under which records are pulled one at a time, so the pull after a CHECKPOINT is the first thing after its commit. The
/// last operator of the rules version has a stage of its own.
fn one_at_a_time(kill: Kill, rules_version: u32) -> Plan {
    Plan {
        kill: Some(kill),
        topology: PlanTopology { partition: vec![chain_len(rules_version) as u64 - 1, 1],'''),
('''    plans_around(barriers, FIRST_FEE - 1, FIRST_FEE, REPEAT_FEE)''','''    plans_around(barriers, FIRST_FEE - 1, FIRST_FEE, REPEAT_FEE, 3)'''),
('''    plans_around(barriers, ONE_HOLD, FIRST_END, SECOND_END)''','''    plans_around(barriers, ONE_HOLD, FIRST_END, SECOND_END, 4)'''),
('''fn plans_around(barriers: &[Barrier], before: u64, first: u64, second: u64) ->''','''fn plans_around(barriers: &[Barrier], before: u64, first: u64, second: u64, rules_version: u32) ->'''),
('''    let after = |epoch_id| Some(Kill { class: KillClass::Commit, epoch_id, index: KillIndex::After, cut: Cut::Whole });
''',''),
('''.position.checked_sub(1)?;
        Some(Kill { class: KillClass::Tick, epoch_id, index: KillIndex::At(position), cut: Cut::Whole })
    };
    [after(before), tick(first), after(first), tick(second)].into_iter().map(|kill| kill.map(one_at_a_time)).collect()
}
''','''.position.checked_sub(1)?;
        Some(tick_returned(epoch_id, position))
    };
    let kills = [Some(after_commit(before)), tick(first), Some(after_commit(first)), tick(second)];
    kills.into_iter().map(|kill| kill.map(|kill| one_at_a_time(kill, rules_version))).collect()
}

/// A kill at the first pull after the commit of an epoch.
fn after_commit(epoch_id: u64) -> Kill {
    Kill { class: KillClass::Commit, epoch_id, index: KillIndex::After, cut: Cut::Whole }
}

/// A kill when the handler has returned from the TICK at this place of the stream, before the barrier of this epoch.
fn tick_returned(epoch_id: u64, position: u64) -> Kill {
    Kill { class: KillClass::Tick, epoch_id, index: KillIndex::At(position), cut: Cut::Whole }
}

/// The explicit plans that kill Y1 on both sides of the barrier that commits a count, and on both sides of the one that
/// commits its reset: when the TICK of 8 February at 11:00, which settles the window of the counted request, has returned,
/// right after the commit of 9 February, when the TICK of 11 February at 00:00 has returned, and right after its commit.
/// `None` for a stream without those TICKs.
// @spec NC-GYM-CARD-PROOF-1291
pub(crate) fn limit_plans(records: &[WireRecord]) -> Option<Vec<Plan>> {
    // 8 and 11 February 2028, in days from the epoch.
    const EIGHTH: u64 = 21_222;
    let tick = |epoch_id, timestamp_ns| {
        let position = records.iter().position(|r| r.status_flag == status::TICK && r.timestamp_ns == timestamp_ns)?;
        Some(tick_returned(epoch_id, position as u64))
    };
    let kills = [tick(COUNTED, EIGHTH * DAY_NS + DAY_NS / 24 * 11), Some(after_commit(COUNTED)), tick(CLOSED, (EIGHTH + 3) * DAY_NS), Some(after_commit(CLOSED))];
    kills.into_iter().map(|kill| kill.map(|kill| one_at_a_time(kill, 5))).collect()
}
'''),
('        EXPIRIES => 4,\n','        EXPIRIES => 4,\n        LIMITS => 5,\n'),
('''    let fixture = stream_of(name).ok_or_else(|| ProofError::new(70, format!("no stream is named {name}")))?;
''','''    if name == LIMITS {
        return stream_of_limits()?.write(dir, &name.to_ascii_lowercase()).map(|_| ());
    }
    let fixture = stream_of(name).ok_or_else(|| ProofError::new(70, format!("no stream is named {name}")))?;
'''),
('''/// Whether the kills are aimed at one place''','''/// The stream of [`LIMITS`].
fn stream_of_limits() -> Result<EdgeStream, ProofError> {
    limit_stream(LIMITS).ok_or_else(|| ProofError::new(70, format!("no limit case is named {LIMITS}")))
}

/// Whether the kills are aimed at one place'''),
('use super::compare::payments::{payment_cases, STOPPED_AT};','use super::compare::payments::{payment_cases, EdgeStream, STOPPED_AT};'),
('matches!(schedule, Schedule::Uncredited | Schedule::Fees | Schedule::Expiries)','matches!(schedule, Schedule::Uncredited | Schedule::Fees | Schedule::Expiries | Schedule::Limits)'),
('NC-GYM-CARD-PROOF-1087, NC-GYM-CARD-PROOF-1235\npub(crate) fn demands','NC-GYM-CARD-PROOF-1087, NC-GYM-CARD-PROOF-1235, NC-GYM-CARD-PROOF-1293\npub(crate) fn demands'),
('(PROOF-623, PROOF-725, PROOF-1087, PROOF-1235).','(PROOF-623, PROOF-725, PROOF-1087, PROOF-1235, PROOF-1293).'),
('''    let expiries = id == KillCase { stream: EXPIRIES, schedule: Schedule::Expiries }.id();
''','''    let expiries = id == KillCase { stream: EXPIRIES, schedule: Schedule::Expiries }.id();
    let limits = id == KillCase { stream: LIMITS, schedule: Schedule::Limits }.id();
'''),
('''    if uncredited || fees || expiries ||''','''    if limits {
        owed.extend([(assertion::AT_REST, 2), (assertion::LIMITS, 1)]);
    }
    if uncredited || fees || expiries || limits ||'''),
('and the same for versions 3 and 4. The sums of [`judge`] are over all streams, and those of version 1 reach them by themselves.','and the same for\n/// each later version. The sums of [`judge`] are over all streams, and those of version 1 reach them by themselves.'),
('NC-GYM-CARD-PROOF-1099, NC-GYM-CARD-PROOF-1225\npub','NC-GYM-CARD-PROOF-1099, NC-GYM-CARD-PROOF-1225, NC-GYM-CARD-PROOF-1292\npub'),
('for noted in [2, 3, 4] {','for noted in [2, 3, 4, 5] {'),
('charged a fee or ended a hold in memory.','charged a fee, ended a hold or set a\n/// count back in memory.'),
('NC-GYM-CARD-PROOF-1086, NC-GYM-CARD-PROOF-1223\nfn killed','NC-GYM-CARD-PROOF-1086, NC-GYM-CARD-PROOF-1223, NC-GYM-CARD-PROOF-1291\nfn killed'),
('over F0 and L26 the values','over F0, L26 and Y1 the values'),
('NC-GYM-CARD-PROOF-1224, NC-GYM-CARD-PROOF-1235\npub(crate) fn judge_killed','NC-GYM-CARD-PROOF-1224, NC-GYM-CARD-PROOF-1235, NC-GYM-CARD-PROOF-1293, NC-GYM-CARD-PROOF-1295\npub(crate) fn judge_killed'),
('''        Schedule::Expiries => Some((assertion::EXPIRIES, &LAST_OF_L26)),
''','''        Schedule::Expiries => Some((assertion::EXPIRIES, &LAST_OF_L26)),
        Schedule::Limits => Some((assertion::LIMITS, &LAST_OF_Y1)),
'''),
('of the second expiry has a hold.','of the second expiry has a hold; of\n/// Y1, one of an earlier barrier than that of its last request has another count or another next number.'),
('wrong_at_the_end(killed, required)','wrong_at_the_end(killed, required, rules_version(case.stream))'),
('fn wrong_at_the_end(dir: &Path, required: &[LastValue])','fn wrong_at_the_end(dir: &Path, required: &[LastValue], version: u32)'),
('''        // No later version than 4 moves these fields.
        let found = wire::field(kind, name, 4)?''','''        let found = wire::field(kind, name, version)?'''),
('''        Schedule::Survivor0 => {
            let plans = barrier''','''        Schedule::Limits => {
            let plans = limit_plans(&stream_of_limits()?.records);
            KillChoice::Plans(plans.ok_or_else(|| ProofError::new(1, "the stream lacks a TICK at which it is killed"))?)
        }
        Schedule::Survivor0 => {
            let plans = barrier'''),
])
# the harness of tests/alloc.rs follows the chain
sub('tests/alloc.rs',[
('''/// The operators in chain order, in the cases of §11.4, whose streams are of versions 1 to 3.
const OPERATORS: [&str; 3] = ["card.edge", "card.network", "card.issuer"];
''','''/// The operators of `short` and `hostile` in chain order, over which the 48 cases and most of their defects are.
const OPERATORS: [&str; 3] = ["card.edge", "card.network", "card.issuer"];
/// Those of rules version 5.
const OPERATORS_OF_VERSION_5: [&str; 4] = ["card.edge", "card.network", "card.limit", "card.issuer"];
'''),
('''/// The topology of a case; batch''','''impl Stream {
    /// The names of its operators in chain order.
    fn operators(&self) -> &'static [&'static str] {
        if self.manifest.rules_version() >= 5 { &OPERATORS_OF_VERSION_5 } else { &OPERATORS }
    }
}

/// The topology of a case; batch'''),
('''/// The logs of a case.
#[derive(Default)]
struct Logs {
    operators: [Arc<Mutex<OperatorLog>>; 3],
    handler: Arc<Mutex<HandlerLog>>,
}
''','''/// The logs of a case, one for each operator of its stream.
struct Logs {
    operators: Vec<Arc<Mutex<OperatorLog>>>,
    handler: Arc<Mutex<HandlerLog>>,
}

impl Logs {
    fn of(stream: &Stream) -> Logs {
        Logs { operators: stream.operators().iter().map(|_| Arc::default()).collect(), handler: Arc::default() }
    }
}
'''),
('NC-GYM-CARD-PROOF-1042, NC-GYM-CARD-PROOF-1044\nfn run_case','NC-GYM-CARD-PROOF-1042, NC-GYM-CARD-PROOF-1044, NC-GYM-CARD-PROOF-1315\nfn run_case'),
('(SimWorld::new(), Logs::default());','(SimWorld::new(), Logs::of(stream));'),
('''    let operators = logs.operators.each_ref().map(|log| log.lock().unwrap());
    let handler''','''    let names = stream.operators();
    let operators: Vec<_> = logs.operators.iter().map(|log| log.lock().unwrap()).collect();
    let handler'''),
('position {position}", OPERATORS[index], allocations(','position {position}", names[index], allocations('),
('''| operators.each_ref().map(|log| f(log));''','''| operators.iter().map(|log| f(log)).collect::<Vec<u64>>();'''),
('format!("records handled by {}", OPERATORS[index])','format!("records handled by {}", names[index])'),
('format!("more than one record in a call of {}", OPERATORS[index])','format!("more than one record in a call of {}", names[index])'),
('format!("never more than one record in a call of {}", OPERATORS[index])','format!("never more than one record in a call of {}", names[index])'),
("operators: &[MutexGuard<'_, OperatorLog>; 3]","operators: &[MutexGuard<'_, OperatorLog>]"),
])
# the list
p='mutants/mutants.txt'; s=open(R+p).read()
e=subprocess.check_output(['python3',sys.path[0]+'/limit_mutants.py','entries'],text=True)
i=s.index('mutant M-HOLD-MEMORY'); j=s.index('\n\n#',i)+2
# the harness entries begin there
open(R+p,'w').write(s[:j]+e+s[j:])
