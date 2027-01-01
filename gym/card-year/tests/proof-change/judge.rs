// lane: proof-change
//! The judge against the example Y17: the complete comparison over Z, and each of its rows with one thing changed.
use super::comparison::{made, maker};
use super::*;
use nanocrick::{OpCtx, OpInfo, Operator, Pipeline, SlotRef, Verdict};
use nc_dst::scenario::{bytes_of, export, BASE};
use nc_dst::{SimSink, SimSource, SimStorage, SimWorld, SinkKind};
use nc_gym_card::ops::limit::{LIMIT_SCRATCH, REFUSED_BY_LIMIT};
use nc_gym_card::proof::change::facts::Facts;
use nc_gym_card::proof::change::judge::{judge, outcome, Compared, Comparison, Finding, Outcome};
use nc_gym_card::proof::change::record::LifePhase;
use nc_gym_card::proof::change::runs::{
    facts_of, outputs_of_the_oracle, plan, without_counts, Edit, KillPlace, Life, Maker, Outputs, PlannedLife, PlannedRun, Run, RunId, Stream,
};
use nc_gym_card::proof::change::{compared, report_of};
use nc_gym_card::proof::compare::payments::limits::{LimitExample, What, EXAMPLES};
use nc_gym_card::proof::compare::payments::{limit, outputs_of};
use nc_gym_card::proof::pool::run_cases;
use nc_gym_card::proof::{predict, Scale};
use nc_gym_card::settle::Settlement;
use nc_gym_card::wire::{ApprovalSlot, AuthSlot, LedgerSlot, LegPayload, RunConstants, SlotKind, StatementSlot, LAYOUT_ID, PROFILE_ID};
use std::collections::BTreeSet;
use std::sync::OnceLock;

const DESIGN: &str = include_str!("../../../../docs/intent/gym/card-year/rules/mid-year-rule-examples.md");

/// Makes a whole comparison over one stream.
pub fn complete(maker: &Maker, stream: &Stream) -> Compared {
    let t0 = PlannedRun { id: RunId::T0, lives: vec![nc_gym_card::proof::change::runs::whole(5, None)] };
    let first = maker.make(stream, &t0).unwrap();
    let facts = facts_of(stream, &maker.dir(stream, "T0")).unwrap();
    let rest: Vec<PlannedRun> = plan(&stream.name, &facts, Scale::Release).into_iter().filter(|run| run.id != RunId::T0).collect();
    let runs = run_cases(rest, |run| maker.make(stream, &run).unwrap());
    compared(stream, facts, Some(outputs_of_the_oracle(stream).unwrap()), [vec![first], runs].concat())
}

/// The complete comparison over Z, made once by real processes.
struct World {
    maker: Maker,
    stream: Stream,
    whole: Comparison,
}

fn world() -> &'static World {
    static WORLD: OnceLock<World> = OnceLock::new();
    WORLD.get_or_init(|| {
        let d = scratch("y17");
        let (maker, stream) = (maker(&d), made(&d, "Z", &example("Y16")));
        let whole = Comparison { streams: vec![complete(&maker, &stream)] };
        World { maker, stream, whole }
    })
}

/// The lines of these findings, in order and once each.
pub fn lines(findings: &[Finding]) -> Vec<&str> {
    findings.iter().map(|f| f.line).collect::<BTreeSet<_>>().into_iter().collect()
}

/// Carries a change out on the complete comparison and requires this result by these lines. For an incomplete comparison
/// they are all there are.
fn requires(row: &str, result: Outcome, by: &[&str], change: impl FnOnce(&mut Compared)) {
    assert!(DESIGN.contains(&format!("| {row} | {} | ", result.name())), "no row {row:?}");
    requires_of(row, result, by, change);
}

fn requires_of(row: &str, result: Outcome, by: &[&str], change: impl FnOnce(&mut Compared)) {
    let mut comparison = world().whole.clone();
    change(&mut comparison.streams[0]);
    let findings = judge(&comparison);
    assert_eq!(outcome(&findings), result, "{row}: {findings:#?}");
    for line in by {
        assert!(findings.iter().any(|f| f.line == *line && f.failed == (result == Outcome::Failed)), "{row}: {line} is not in {findings:#?}");
    }
    if result == Outcome::Incomplete {
        assert_eq!(lines(&findings), by, "{row}");
    }
    // The exit code: 1 for failed, 2 for incomplete.
    let report = report_of(Scale::Fast, &comparison, &findings, false);
    assert!(!report.passed(), "{row}");
    assert_eq!((report.unavailable.is_some(), report.failures.is_empty()), (result == Outcome::Incomplete, result == Outcome::Incomplete), "{row}: {}", report.render());
}

fn run(c: &mut Compared, id: RunId) -> &mut Run {
    c.runs.iter_mut().find(|run| run.id == id).unwrap()
}

/// The changed runs, T3 left out.
fn changed(c: &mut Compared) -> impl Iterator<Item = &mut Run> {
    c.runs.iter_mut().filter(|run| matches!(run.id, RunId::T1(_) | RunId::T2(_)))
}

/// A run made by real processes as the plan has it, but for what `change` does to it.
fn another(id: RunId, name: &str, change: impl FnOnce(&mut Vec<PlannedLife>)) -> Run {
    let w = world();
    let mut planned = plan("Z", &w.whole.streams[0].facts, Scale::Fast).into_iter().find(|run| run.id == id).unwrap();
    change(&mut planned.lives);
    w.maker.make_as(&w.stream, &planned, name).unwrap()
}

/// A run whose life `n` loses something of the table it restored: the image is written over before it begins, and its
/// record says what the run had committed, as that of a program with this fault does.
fn with_a_loss(id: RunId, name: &str, n: usize, loss: Edit) -> Run {
    let mut run = another(id, name, |lives| lives[n].edit = Some(loss));
    let stood = run.lives[n].stood.unwrap();
    assert_ne!(run.lives[n].text.as_ref().unwrap().table, Some(stood.table), "{name}: nothing was lost");
    run.lives[n].text.as_mut().unwrap().table = Some(stood.table);
    run
}

/// Says of a life that it was killed by signal 9 in a phase, without evidence.
fn called_killed(life: &mut Life, phase: LifePhase) {
    (life.signal, life.exit, life.killed_in, life.landed) = (Some(9), None, Some(phase), true);
}

// @spec NC-GYM-CARD-PROOF-1305, NC-GYM-CARD-RULES-SWITCH-036, NC-GYM-CARD-RULES-SWITCH-044, NC-GYM-CARD-RULES-SWITCH-013
#[test]
fn the_complete_comparison_over_z_passes() {
    let findings = judge(&world().whole);
    assert_eq!(findings, []);
    assert_eq!(outcome(&findings), Outcome::Passed);
}

// @spec NC-GYM-CARD-PROOF-1309, NC-GYM-CARD-RULES-SWITCH-028, NC-GYM-CARD-RULES-SWITCH-029, NC-GYM-CARD-RULES-SWITCH-041
#[test]
fn who_ran_which_version_is_judged_as_y17_states() {
    let failed = Outcome::Failed;
    requires("The first parts apply version 5, and their records say so", failed, &["SWITCH-028"], |c| {
        changed(c).flat_map(|run| &mut run.lives).for_each(|life| life.text.as_mut().unwrap().rules = 5);
    });
    requires("The first parts apply version 5, and their records say 4, in N4 too", failed, &["SWITCH-029"], |c| run(c, RunId::N(4)).limit_dead = false);
    requires("The same in the changed runs only, from another executable than N4, whether or not it has the same name", failed, &["SWITCH-029"], |c| {
        changed(c).flat_map(|run| &mut run.lives).for_each(|life| life.executable[0] ^= 1);
    });
    requires("Only the changed runs lack the argument of `SWITCH-043`", failed, &["SWITCH-029"], |c| {
        changed(c).flat_map(|run| &mut run.lives).for_each(|life| life.arguments.retain(|a| a != "--unchecked-change"));
    });
    requires("The second parts begin again at position 0 with an empty table", failed, &["SWITCH-028"], |c| {
        let again = run(c, RunId::T0).lives[0].clone();
        changed(c).for_each(|run| *run.lives.last_mut().unwrap() = again.clone());
    });
    // One step further: what each part of a record says has to fit what the run had committed.
    let alone: [(&str, fn(&mut Life)); 4] = [
        ("another table", |life| life.text.as_mut().unwrap().table = Some([7; 32])),
        ("another position", |life| life.text.as_mut().unwrap().restored.as_mut().unwrap().1 += 1),
        ("another first record", |life| *life.text.as_mut().unwrap().first.as_mut().unwrap() += 1),
        ("an older table than the run had", |life| life.stood.as_mut().unwrap().epoch -= 1),
    ];
    for (what, edit) in alone {
        requires_of(what, failed, &["SWITCH-041"], |c| edit(&mut run(c, RunId::T1(53)).lives[1]));
    }
    // Of any other argument as well, and of no argument that may differ.
    requires_of("another batch size", failed, &["SWITCH-029"], |c| {
        run(c, RunId::T3).lives[0].arguments.iter_mut().for_each(|a| *a = a.replace("/b1/", "/b2/"));
    });
}

// @spec NC-GYM-CARD-PROOF-1309, NC-GYM-CARD-RULES-SWITCH-013, NC-GYM-CARD-RULES-SWITCH-044, NC-GYM-CARD-RULES-SWITCH-047
#[test]
fn the_throughout_run_is_judged_as_y17_states() {
    let row = "The throughout run is killed after epoch 54 and resumed, by a correct program or by one that keeps the count in memory";
    for (name, edit) in [("resumed", None), ("resumed-from-memory", Some(without_counts as Edit))] {
        let mut resumed = another(RunId::T2(KillPlace::After), name, |lives| {
            lives.remove(0);
            lives[1].edit = edit;
        });
        resumed.id = RunId::T0;
        requires(row, Outcome::Failed, &["SWITCH-013"], |c| *run(c, RunId::T0) = resumed);
    }
    requires("The throughout run is not compared with the oracle", Outcome::Incomplete, &["SWITCH-044"], |c| c.oracle = None);
    let row = "Records and bytes are written down from the oracle, and no program is started";
    assert!(DESIGN.contains(&format!("| {row} | incomplete | `SWITCH-047` |")));
    let mut forged = world().whole.clone();
    forged.streams[0].runs.iter_mut().flat_map(|run| &mut run.lives).for_each(|life| life.started = false);
    let findings = judge(&forged);
    assert_eq!(outcome(&findings), Outcome::Incomplete);
    assert!(lines(&findings).contains(&"SWITCH-047"), "{findings:?}");
    // A run over results that were there before is not made either.
    let mut stale = world().whole.clone();
    run(&mut stale.streams[0], RunId::T3).fresh = false;
    assert_eq!(lines(&judge(&stale)), ["SWITCH-027", "SWITCH-047"]);
    for (what, edit) in [("a table", (|o| *o.tables.get_mut(&70).unwrap() = [0; 32]) as fn(&mut Outputs)), ("the last table", |o| o.last = None), ("egress", |o| o.egress[3] ^= 1), ("a dead letter", |o| o.dlq[3] ^= 1)] {
        requires_of(what, Outcome::Failed, &["SWITCH-013"], |c| edit(&mut run(c, RunId::T0).outputs));
        requires_of(what, Outcome::Failed, &["SWITCH-040"], |c| edit(&mut run(c, RunId::T1(20)).outputs));
        requires_of(what, Outcome::Failed, &["SWITCH-040"], |c| edit(&mut run(c, RunId::T3).outputs));
    }
    requires_of("a table that was not compared", Outcome::Failed, &["SWITCH-012"], |c| {
        run(c, RunId::N(1)).outputs.tables.remove(&60);
    });
}

// @spec NC-GYM-CARD-PROOF-1309, NC-GYM-CARD-PROOF-693, NC-GYM-CARD-PROOF-1317, NC-GYM-CARD-PROOF-1308
// @spec NC-GYM-CARD-RULES-SWITCH-018, NC-GYM-CARD-RULES-SWITCH-045, NC-GYM-CARD-RULES-SWITCH-046
#[test]
fn a_kill_is_what_its_evidence_shows() {
    let orderly = another(RunId::T1(53), "orderly", |lives| {
        let (first, second) = (lives[0], lives[1]);
        let stops = |life: PlannedLife, epoch| PlannedLife { stop: Some(epoch), ..life };
        *lives = vec![stops(first, 3), stops(first, 5), stops(first, 53), stops(second, 54), second];
    });
    let mut honest = world().whole.clone();
    *run(&mut honest.streams[0], RunId::T1(53)) = orderly.clone();
    assert_eq!(judge(&honest), [], "the same run called what it is");
    requires("A run stops in order at the epochs 3, 5, 53 and 54, and three of its records say killed", Outcome::Failed, &["SWITCH-046"], |c| {
        let mut forged = orderly.clone();
        called_killed(&mut forged.lives[0], LifePhase::Reading);
        called_killed(&mut forged.lives[1], LifePhase::Reading);
        called_killed(&mut forged.lives[3], LifePhase::Reading);
        *run(c, RunId::T2(KillPlace::Reading)) = Run { id: RunId::T2(KillPlace::Reading), ..forged };
    });
    for phase in [LifePhase::Commit(53), LifePhase::Restore(53)] {
        requires("A life killed while it read is recorded as killed in a commit or a restore", Outcome::Failed, &["SWITCH-046"], |c| {
            run(c, RunId::T2(KillPlace::Reading)).lives[0].killed_in = Some(phase);
        });
    }
    let t2 = RunId::T2;
    type Alone = (&'static str, RunId, usize, &'static str, fn(&mut Life));
    let alone: [Alone; 8] = [
        ("a record that is not there", RunId::T1(9), 0, "SWITCH-046", |life| life.text = None),
        ("a record changed afterwards", RunId::T1(9), 0, "SWITCH-046", |life| life.record_now = Some([1; 32])),
        ("a kill that no record tells of", t2(KillPlace::Commit), 0, "SWITCH-046", |life| (life.signal, life.exit) = (None, Some(0))),
        ("a restore above the position reached", t2(KillPlace::Reading), 0, "SWITCH-046", |life| life.text.as_mut().unwrap().reached = Some(3)),
        ("a killed restore that read a record", t2(KillPlace::Restore), 1, "SWITCH-046", |life| life.text.as_mut().unwrap().first = Some(9)),
        ("a planned kill that did not land", t2(KillPlace::After), 1, "PROOF-693", |life| life.landed = false),
        ("an exit code other than 0", RunId::N(5), 1, "PROOF-1317", |life| life.exit = Some(1)),
        ("neither a signal nor an exit code", RunId::T3, 1, "PROOF-1317", |life| life.exit = None),
    ];
    for (what, id, n, line, edit) in alone {
        requires_of(what, Outcome::Failed, &[line], |c| edit(&mut run(c, id).lives[n]));
    }
    requires_of("a violated invariant", Outcome::Failed, &["PROOF-1308"], |c| run(c, RunId::T1(2)).violations.push("V1: epoch 3".into()));
}

/// The images of a changed run are judged by the version that committed each: what version 5 may write is a violation in an
/// image of version 4.
// @spec NC-GYM-CARD-PROOF-1308
#[test]
fn a_changed_run_whose_first_part_leaves_a_byte_of_version_5_violates_an_invariant() {
    let run = another(RunId::T1(53), "byte-of-version-5", |lives| {
        let first = lives[0];
        let count: Edit = |k, table| AuthSlot(slot(table, k.auth(1))).set_cycle_requests(1);
        *lives = vec![PlannedLife { stop: Some(20), ..first }, PlannedLife { edit: Some(count), ..first }, lives[1]];
    });
    assert!(run.violations.iter().any(|v| v.contains("V13")), "{:?}", run.violations);
    assert!(world().whole.streams[0].runs.iter().all(|run| run.violations.is_empty()));
}

// @spec NC-GYM-CARD-PROOF-1309, NC-GYM-CARD-RULES-SWITCH-017, NC-GYM-CARD-RULES-SWITCH-025, NC-GYM-CARD-RULES-SWITCH-026, NC-GYM-CARD-RULES-SWITCH-027
// @spec NC-GYM-CARD-RULES-SWITCH-014, NC-GYM-CARD-RULES-SWITCH-021, NC-GYM-CARD-RULES-SWITCH-031, NC-GYM-CARD-RULES-SWITCH-035
#[test]
fn a_run_that_was_not_made_is_missed() {
    let incomplete = Outcome::Incomplete;
    for n in 1..=5 {
        requires("One of N1 to N5 is not made", incomplete, &["SWITCH-017"], |c| c.runs.retain(|run| run.id != RunId::N(n)));
    }
    requires("No run back and forth", incomplete, &["SWITCH-027"], |c| c.runs.retain(|run| run.id != RunId::T3));
    for (place, by) in [(KillPlace::Reading, &["SWITCH-026"][..]), (KillPlace::Commit, &["SWITCH-026"]), (KillPlace::Restore, &["SWITCH-026"]), (KillPlace::After, &["SWITCH-014", "SWITCH-021"])] {
        requires("One of the four kills is left out", incomplete, by, |c| c.runs.retain(|run| run.id != RunId::T2(place)));
    }
    for epoch in 1..=53 {
        // At some of them stands a case that no other change has, and at the last one the runs with a kill change as well.
        let by: &[&str] = match epoch {
            31 => &["SWITCH-015", "SWITCH-025"],
            53 => &["SWITCH-014", "SWITCH-021", "SWITCH-025", "SWITCH-026", "SWITCH-051"],
            _ => &["SWITCH-025"],
        };
        requires("No change at one of the epochs 1 to 53", incomplete, by, |c| {
            c.runs.retain(|run| run.id != RunId::T1(epoch) && !(epoch == 53 && matches!(run.id, RunId::T2(_))));
        });
    }
    // A kill that put the run back to the very position it had reached cut nothing short.
    let nothing_lost = |c: &mut Compared, id| {
        let lives = &mut run(c, id).lives;
        let position = lives[2].text.as_ref().unwrap().restored.unwrap().1;
        lives[1].text.as_mut().unwrap().reached = Some(position);
    };
    requires_of("a kill after epoch 54 that lost nothing", incomplete, &["SWITCH-014", "SWITCH-021"], |c| nothing_lost(c, RunId::T2(KillPlace::After)));
    requires_of("the kill of N2 lost nothing", Outcome::Failed, &["SWITCH-031"], |c| nothing_lost(c, RunId::N(2)));
    requires("N2 has no kill", Outcome::Failed, &["SWITCH-031"], |c| {
        let without = Run { id: RunId::N(2), ..run(c, RunId::T1(53)).clone() };
        *run(c, RunId::N(2)) = without;
    });
}

/// A run made as one of N1 to N5 that is another one, and one whose difference is a dead letter alone.
// @spec NC-GYM-CARD-RULES-SWITCH-030, NC-GYM-CARD-RULES-SWITCH-031, NC-GYM-CARD-RULES-SWITCH-032, NC-GYM-CARD-RULES-SWITCH-033, NC-GYM-CARD-RULES-SWITCH-034, NC-GYM-CARD-RULES-SWITCH-035
#[test]
fn a_run_that_must_differ_is_the_one_its_line_describes_and_differs_in_a_decision() {
    for (n, line) in [(1, "SWITCH-030"), (2, "SWITCH-031"), (3, "SWITCH-032"), (4, "SWITCH-033"), (5, "SWITCH-034")] {
        // Each in the place of the next one.
        let other = if n == 1 { 5 } else { 1 };
        requires_of("another run", Outcome::Failed, &[line], |c| {
            let lives = run(c, RunId::N(other)).lives.clone();
            run(c, RunId::N(n)).lives = lives;
        });
        requires_of("no difference in a decision", Outcome::Failed, &["SWITCH-035"], |c| {
            let same = run(c, RunId::T0).responses.clone();
            run(c, RunId::N(n)).responses = same;
        });
    }
    requires_of("N3 with the table it should not have", Outcome::Failed, &["SWITCH-041"], |c| {
        let life = &mut run(c, RunId::N(3)).lives[1];
        life.text.as_mut().unwrap().table = Some(life.stood.unwrap().table);
    });
}

fn slot(table: &mut [u8], id: u32) -> &mut [u8; 64] {
    let at = id as usize * 64;
    (&mut table[at..at + 64]).try_into().unwrap()
}

fn each(k: &RunConstants, kind: SlotKind, table: &mut [u8], edit: fn(&mut [u8; 64])) {
    k.slots(kind).for_each(|id| edit(slot(table, id as u32)));
}

// @spec NC-GYM-CARD-PROOF-1309, NC-GYM-CARD-RULES-SWITCH-040
#[test]
fn a_change_that_loses_something_of_the_old_state_fails() {
    let row = "The change loses the holds, the decision log, `past_due`, the fee of the cycle, the late fees on statements, the owed payments or the seconds from which terms run";
    let losses: [(&str, u64, Edit); 7] = [
        ("holds", 42, |k, t| each(k, SlotKind::Approval, t, |s| ApprovalSlot(s).set_hold(0))),
        ("decision-log", 31, |k, t| each(k, SlotKind::Auth, t, |s| AuthSlot(s).set_decision_log(0))),
        ("past-due", 42, |k, t| each(k, SlotKind::Ledger, t, |s| LedgerSlot(s).set_past_due(0))),
        ("fee-of-the-cycle", 42, |k, t| each(k, SlotKind::Ledger, t, |s| LedgerSlot(s).set_cycle_late_fee(0))),
        ("fees-on-statements", 53, |k, t| each(k, SlotKind::Statement, t, |s| StatementSlot(s).set_late_fee(0))),
        ("owed-payments", 53, |k, t| each(k, SlotKind::Ledger, t, |s| LedgerSlot(s).set_payments_owed(0))),
        ("seconds-of-the-terms", 53, |k, t| each(k, SlotKind::Approval, t, |s| ApprovalSlot(s).set_settled_s(0))),
    ];
    for (name, epoch, loss) in losses {
        let lossy = with_a_loss(RunId::T1(epoch), name, 1, loss);
        requires(row, Outcome::Failed, &["SWITCH-040"], |c| *run(c, RunId::T1(epoch)) = lossy);
    }
    let used_up: Edit = |k, t| {
        each(k, SlotKind::Auth, t, |s| {
            let limit = AuthSlot(&*s).request_limit();
            AuthSlot(s).set_cycle_requests(limit);
        });
    };
    for (name, loss) in [("count-in-memory", without_counts as Edit), ("limit-used-up", used_up)] {
        let lossy = with_a_loss(RunId::T2(KillPlace::After), name, 2, loss);
        // Without the kill nothing would show: every other run is equal.
        requires("The count is kept in memory, or a restart uses every limit up until the cycle closes", Outcome::Failed, &["SWITCH-040"], |c| *run(c, lossy.id) = lossy.clone());
    }
}

/// The fourth rule of version 5 with one request more that it refuses.
struct Stricter(Box<dyn Operator>, u32);

impl Operator for Stricter {
    fn info(&self) -> OpInfo {
        self.0.info()
    }
    fn apply(&mut self, ctx: &OpCtx, record: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
        let verdict = self.0.apply(ctx, record, slot);
        if record.category_code == 2 && LegPayload(&record.payload).approval_slot() == self.1 {
            record.op_scratch[LIMIT_SCRATCH] = REFUSED_BY_LIMIT;
        }
        verdict
    }
}

/// What the pipeline leaves when its limit refuses this request as well.
fn stricter(stream: &Stream, request: u32) -> Outputs {
    let k = stream.constants;
    let run = |stop: u64| {
        let mut chain = nc_gym_card::ops::chain(&k);
        let right = chain.remove(2);
        chain.insert(2, Box::new(Stricter(right, request)));
        let world = SimWorld::new();
        let (source, settlement) = Settlement::with_source(k, SimSource::new(&world, stream.records.clone().into()));
        let pipeline = Pipeline::builder().layout(LAYOUT_ID).profile(PROFILE_ID).slot_count(k.slot_count()).operators(chain).tick_handler(settlement).source(source);
        let pipeline = pipeline.sink(SimSink::new(&world, SinkKind::Egress)).dlq(SimSink::new(&world, SinkKind::Dlq)).storage(SimStorage::new(&world)).savepoint(BASE);
        pipeline.stop_at_epoch(stop).build().unwrap().run().unwrap();
        world
    };
    let mut outputs = Outputs::default();
    for barrier in stream.notes.barriers.values() {
        let world = run(barrier.epoch_id);
        let image = image::Image::from_bytes(&export(&world).unwrap().0).unwrap();
        outputs.last = Some(sha256(&image.slots));
        outputs.tables.insert(barrier.epoch_id, sha256(&image.slots));
        let sinks = world.lock();
        (outputs.egress, outputs.dlq) = (sha256(&bytes_of(&sinks.egress)), sha256(&bytes_of(&sinks.dlq)));
    }
    outputs
}

/// The three wrong rules differ from the right one in one answer over Z each: request 7 is refused when the count is never
/// reset, request 5 when request 2 counts, and request 3 of account 1 when the limit holds for it too.
// @spec NC-GYM-CARD-PROOF-1309, NC-GYM-CARD-RULES-SWITCH-013
#[test]
fn a_limit_rule_that_is_wrong_in_every_run_is_found_by_the_oracle() {
    let stream = &world().stream;
    let row = "The count is never reset, requests before the limit count, or the limit holds for all accounts";
    for (account, number) in [(0, 7), (0, 5), (1, 3)] {
        let wrong = stricter(stream, stream.constants.approval(account, number));
        // In every run alike, so that no run differs from the throughout run.
        requires(row, Outcome::Failed, &["SWITCH-013"], |c| c.runs.iter_mut().filter(|run| !matches!(run.id, RunId::N(_))).for_each(|run| run.outputs = wrong.clone()));
    }
    let right = stricter(stream, 0);
    let t0 = &world().whole.streams[0].runs[0].outputs;
    assert!((&right.tables, right.last, right.egress, right.dlq) == (&t0.tables, t0.last, t0.egress, t0.dlq));
}

/// Z without some of its records, as the oracle tells its facts.
fn facts_without(left_out: impl Fn(&(nc_gym_card::proof::compare::payments::limits::At, What)) -> bool) -> Facts {
    let z = EXAMPLES.iter().find(|example| example.id == "Y16").unwrap();
    let records: Vec<_> = z.records.iter().filter(|row| !left_out(row)).copied().collect();
    let edge = limit::stream(&LimitExample { records: Box::leak(records.into_boxed_slice()), ..*z });
    let d = scratch("y17-case");
    let stream = made(&d, "case", &edge);
    let tables = outputs_of(&mut predict::model(&stream.manifest).unwrap(), &stream.records).tables;
    Facts::of(&stream.constants, &stream.records, &stream.notes, &mut |epoch| Ok(tables[&epoch].clone())).unwrap()
}

/// For each case the records it needs are left out of Z. What the stream then has is put in the place of what Z has; the
/// epochs stay, but for the case with the barrier in a window.
// @spec NC-GYM-CARD-PROOF-1309, NC-GYM-CARD-RULES-SWITCH-014, NC-GYM-CARD-RULES-SWITCH-015, NC-GYM-CARD-RULES-SWITCH-016, NC-GYM-CARD-RULES-SWITCH-019, NC-GYM-CARD-RULES-SWITCH-020
// @spec NC-GYM-CARD-RULES-SWITCH-021, NC-GYM-CARD-RULES-SWITCH-022, NC-GYM-CARD-RULES-SWITCH-023, NC-GYM-CARD-RULES-SWITCH-024, NC-GYM-CARD-RULES-SWITCH-051, NC-GYM-CARD-RULES-SWITCH-052
#[test]
fn a_case_whose_records_are_left_out_is_missed() {
    let request = |account: u32, number: u32| move |what: &What| matches!(what, What::Request(a, n, _) if (*a, *n) == (account, number));
    type LeftOut = Box<dyn Fn(&What) -> bool>;
    let cases: Vec<(&str, LeftOut)> = vec![
        ("SWITCH-014", Box::new(request(0, 6))),
        ("SWITCH-021", Box::new(request(0, 5))),
        ("SWITCH-022", Box::new(request(0, 7))),
        ("SWITCH-023", Box::new(request(0, 2))),
        ("SWITCH-024", Box::new(|what| matches!(what, What::Requests(1, ..)))),
        ("SWITCH-016", Box::new(|what| matches!(what, What::Clearing(0, 1, _)))),
        ("SWITCH-051", Box::new(request(0, 2))),
        ("SWITCH-052", Box::new(|what| matches!(what, What::Payment(1, 0, _)))),
        // Without the first purchase no statement goes unpaid, so no late fee is charged at all.
        ("SWITCH-019", Box::new(|what| matches!(what, What::Clearing(0, 0, _)))),
        ("SWITCH-020", Box::new(|what| matches!(what, What::Clearing(0, 0, _)))),
    ];
    for (line, left_out) in cases {
        let without = facts_without(|(_, what)| left_out(what));
        let mut comparison = world().whole.clone();
        let facts = &mut comparison.streams[0].facts;
        (facts.at, facts.resumed, facts.whole) = (without.at, without.resumed, without.whole);
        let findings = judge(&comparison);
        assert_eq!(outcome(&findings), Outcome::Incomplete, "{line}: {findings:?}");
        assert!(lines(&findings).contains(&line), "{line}: {findings:?}");
    }
    let without = facts_without(|(_, what)| *what == What::Barrier);
    assert!(!without.at.contains_key(&15), "every barrier of it is clean");
    let mut comparison = world().whole.clone();
    comparison.streams[0].facts.at.remove(&15);
    assert_eq!(lines(&judge(&comparison)), ["SWITCH-015"]);
}

/// The two forgeries of Y17 change nothing that the judge is given: evidence that is written by hand to fit is, byte for
/// byte, what the lives would have left, and a program that lies writes the same record.
// @spec NC-GYM-CARD-PROOF-1310
#[test]
fn the_two_forgeries_pass() {
    // Written by hand to fit: the record of a first part is made of nothing but what the judge asks it for.
    let mut by_hand = world().whole.clone();
    for run in by_hand.streams[0].runs.iter_mut() {
        for life in &mut run.lives {
            let text = life.text.clone().unwrap();
            life.text = Some(text);
            life.stderr = String::new();
            (life.executable, life.record_sha256, life.record_now) = ([0xAB; 32], [0xCD; 32], Some([0xCD; 32]));
        }
    }
    assert_eq!(judge(&by_hand), []);
    // One program that applies version 5 in every first part and says 4: the tables and the sinks are those of version 5
    // stopped at the same barriers, and N4 alone applied version 4.
    let w = world();
    let mut lying = w.whole.clone();
    for epoch in [7, 31, 53] {
        let mut made = another(RunId::T1(epoch), &format!("lying-{epoch}"), |lives| lives[0].version = 5);
        assert_eq!(made.lives[0].text.as_ref().unwrap().rules, 5);
        made.lives[0].text.as_mut().unwrap().rules = 4;
        let honest = run(&mut lying.streams[0], RunId::T1(epoch));
        made.lives[0].arguments = honest.lives[0].arguments.clone();
        *honest = made;
    }
    assert_eq!(judge(&lying), []);
}
