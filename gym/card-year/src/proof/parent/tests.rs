// lane: proof-kill
//! The checks after a kill on hand-made values, and whole kill runs of the toy pipeline, sound and broken.

use super::super::epochs::Mark;
use super::super::life::Phase;
use super::super::plan::PlanTopology;
use super::super::probe::toy::{self, parse_kill, Counting, ToyLife, IDS};
use super::super::rundir;
use super::*;
use crate::run::files;
use nc_abi::bytemuck;
use sha2::{Digest, Sha256};

fn evidence(phase: Phase, epoch_id: u64, ordinal: u64, write: Option<(u64, u64, u64)>, calls: Option<u64>) -> Evidence {
    let call = match write {
        Some((0, 4096, _)) => "header",
        Some(_) => "write_at",
        None => "sync_data",
    };
    Evidence { phase, epoch_id, ordinal, call: call.into(), file: "sp.a".into(), write, calls }
}

// @spec NC-GYM-CARD-PROOF-127
#[test]
fn a_life_that_ends_in_any_way_but_signal_9_has_not_landed_its_kill_whatever_its_evidence_says() {
    let (kill, good) = (parse_kill("Commit:3:4:-"), evidence(Phase::Commit, 3, 4, None, None));
    assert_eq!(check_landed(&kill, Ended::Signal(9), Some(&good), 2, &toy::barriers()), Ok(()));
    for ended in [Ended::Exit(0), Ended::Exit(1), Ended::Exit(74), Ended::Exit(9), Ended::Signal(6), Ended::Signal(15), Ended::TimedOut] {
        assert!(check_landed(&kill, ended, Some(&good), 2, &toy::barriers()).is_err(), "{ended:?}");
    }
    assert!(check_landed(&kill, Ended::Signal(9), None, 2, &toy::barriers()).is_err(), "without evidence");
}

/// The survivor before the judged life: the third epoch, of id 3.
const BEFORE: u64 = 3;

fn judge_landed(table: Vec<(&str, Evidence, bool)>) {
    for (plan, seen, landed) in table {
        let got = check_landed(&parse_kill(plan), Ended::Signal(9), Some(&seen), BEFORE, &toy::barriers());
        assert_eq!(got.is_ok(), landed, "{plan} against {seen:?}: {got:?}");
    }
}

fn slots(written: u64) -> Option<(u64, u64, u64)> {
    Some((4096, 12288, written))
}

// @spec NC-GYM-CARD-PROOF-128, NC-GYM-CARD-PROOF-455, NC-GYM-CARD-PROOF-550
#[test]
fn a_kill_has_landed_only_when_phase_epoch_ordinal_and_bytes_are_those_the_plan_asks_for() {
    use Phase::*;
    let (yes, no) = (true, false);
    judge_landed(vec![
        ("Commit:14:4:-", evidence(Commit, 14, 4, slots(12288), None), yes),
        ("Commit:14:4:-", evidence(Commit, 14, 4, slots(12287), None), no),
        ("Commit:14:4:-", evidence(Commit, 14, 5, None, None), no),
        ("Commit:14:4:-", evidence(Commit, 15, 4, None, None), no),
        ("Commit:14:4:-", evidence(Restore, 14, 4, None, None), no),
        ("Commit:14:4:100", evidence(Commit, 14, 4, slots(100), None), yes),
        ("Commit:14:4:100", evidence(Commit, 14, 4, slots(101), None), no),
        ("Commit:14:4:100", evidence(Commit, 14, 4, None, None), no),
        // Past the end.
        ("Commit:14:13:-", evidence(After, 14, 13, None, Some(13)), yes),
        ("Commit:14:15:~3", evidence(After, 14, 13, None, Some(13)), yes),
        ("Commit:14:12:-", evidence(After, 14, 13, None, Some(13)), no),
        ("Commit:14:after:-", evidence(After, 14, 13, None, Some(13)), yes),
        ("Commit:14:after:-", evidence(After, 3, 13, None, Some(13)), no),
        ("Commit:14:after:-", evidence(Commit, 14, 12, None, None), no),
        ("Commit:14:13:-", evidence(After, 14, 13, None, None), no),
        // In a restore the evidence says epoch 0; the plan has to name the survivor before.
        ("Restore:3:16:-", evidence(Restore, 0, 16, None, None), yes),
        ("Restore:3:16:-", evidence(Restore, 3, 16, None, None), no),
        ("Restore:3:16:-", evidence(Restore, 0, 15, None, None), no),
        ("Restore:2:16:-", evidence(Restore, 0, 16, None, None), no),
        ("Restore:0:4:-", evidence(Restore, 0, 4, None, None), no),
        ("Restore:3:17:-", evidence(After, 3, 17, None, Some(17)), yes),
        ("Restore:3:17:-", evidence(After, 0, 17, None, Some(17)), no),
        ("Restore:2:after:-", evidence(After, 2, 17, None, Some(17)), no),
        ("Restore:2:after:-", evidence(After, 3, 17, None, Some(17)), no),
        ("Commit:14:after:-", evidence(After, 14, 13, slots(12288), Some(13)), no),
        // Outside a commit the epoch observed is the one before the interval's.
        ("Source:14:80:-", evidence(Source, 3, 80, None, None), yes),
        ("Source:14:80:-", evidence(Source, 14, 80, None, None), no),
        ("Source:14:80:-", evidence(Source, 3, 81, None, None), no),
        ("Source:14:80:-", evidence(After, 3, 80, None, Some(17)), no),
        ("Source:1:0:-", evidence(Source, 0, 0, None, None), yes),
        ("Source:16:150:-", evidence(Source, 16, 150, None, None), yes),
        ("Source:16:149:-", evidence(Source, 15, 149, None, None), yes),
        ("Source:4:80:-", evidence(Source, 3, 80, None, None), no),
        ("Egress:14:40:57", evidence(Egress, 3, 40, Some((5120, 128, 57)), None), yes),
        ("Egress:14:40:57", evidence(Egress, 3, 40, Some((5120, 128, 58)), None), no),
        ("Egress:14:40:57", evidence(Dlq, 3, 40, Some((5120, 128, 57)), None), no),
        ("Dlq:2:1:0", evidence(Dlq, 1, 1, Some((128, 128, 0)), None), yes),
        ("Tick:14:82:-", evidence(Tick, 3, 82, None, None), yes),
        ("Tick:14:82:-", evidence(Tick, 3, 90, None, None), no),
    ]);
}

// @spec NC-GYM-CARD-PROOF-128
#[test]
fn a_drawn_cut_has_landed_only_with_the_bytes_the_parent_works_out_itself_from_the_length_in_the_evidence() {
    use Phase::Commit;
    let header = |n| Some((0, 4096, n));
    let (yes, no) = (true, false);
    judge_landed(vec![
        ("Commit:14:4:~8", evidence(Commit, 14, 4, slots(12288), None), yes),
        ("Commit:14:4:~8", evidence(Commit, 14, 4, slots(4), None), no),
        ("Commit:14:4:~24577", evidence(Commit, 14, 4, slots(0), None), yes),
        ("Commit:14:4:~24577", evidence(Commit, 14, 4, slots(12288), None), no),
        ("Commit:14:9:~261", evidence(Commit, 14, 9, header(1), None), yes),
        ("Commit:14:9:~261", evidence(Commit, 14, 9, header(130), None), no),
        // A call that writes nothing has no cut.
        ("Commit:14:3:~261", evidence(Commit, 14, 3, None, None), yes),
    ]);
}

// @spec NC-GYM-CARD-PROOF-128, NC-GYM-CARD-PROOF-549, NC-GYM-CARD-PROOF-550
#[test]
fn a_restore_kill_before_the_first_image_names_epoch_0() {
    let seen = evidence(Phase::Restore, 0, 4, None, None);
    let check = |plan: &str, before| check_landed(&parse_kill(plan), Ended::Signal(9), Some(&seen), before, &toy::barriers());
    assert_eq!(check("Restore:0:4:-", 0), Ok(()));
    assert!(check("Restore:1:4:-", 0).is_err());
    // Positions and ids part company after the third epoch.
    assert_eq!(check("Restore:14:4:-", 4), Ok(()));
    assert!(check("Restore:4:4:-", 4).is_err());
}

/// A header of the reference, with offsets that differ by epoch.
fn header(g: u64) -> SavepointHeader {
    SavepointHeader {
        epoch_id: IDS[g as usize - 1],
        ingress_record_offset: 25 * g,
        egress_record_offset: 10 * g,
        dlq_record_offset: g,
        state_root: [g as u8; 32],
        ..bytemuck::Zeroable::zeroed()
    }
}

fn reference() -> Epochs {
    Epochs {
        lives: vec![LifeLine { life: 0, epoch_id: 0, ingress: 0 }],
        applied: Vec::new(),
        epochs: (1..=6).map(|g| toy::epoch_line(Mark::Closed, 0, &header(g))).collect(),
    }
}

/// The names of the checks evaluated, and of those that failed.
fn names(checks: &[Checked]) -> (Vec<&'static str>, Vec<&'static str>) {
    (checks.iter().map(|c| c.assertion).collect(), checks.iter().filter(|c| c.failure.is_some()).map(|c| c.assertion).collect())
}

fn disk(newest: Option<SavepointHeader>, files: bool, survivor: u64) -> (Vec<&'static str>, Vec<&'static str>) {
    names(&check_disk(newest.as_ref(), files, survivor, &toy::barriers(), &reference()))
}

// @spec NC-GYM-CARD-PROOF-130, NC-GYM-CARD-PROOF-131, NC-GYM-CARD-PROOF-132, NC-GYM-CARD-PROOF-141
#[test]
fn the_image_on_disk_must_be_the_predicted_survivor_at_its_checkpoint_with_the_references_header() {
    use assertion::*;
    let all = vec![SURVIVOR, SURVIVOR_INGRESS, SURVIVOR_HEADER];
    assert_eq!(disk(Some(header(3)), true, 3), (all.clone(), vec![]));
    // Older, newer or absent.
    assert!(disk(Some(header(2)), true, 3).1.contains(&SURVIVOR));
    assert!(disk(Some(header(4)), true, 3).1.contains(&SURVIVOR));
    assert!(disk(None, true, 3).1.contains(&SURVIVOR));
    // Each field by itself.
    assert_eq!(disk(Some(SavepointHeader { ingress_record_offset: 74, ..header(3) }), true, 3), (all.clone(), vec![SURVIVOR_INGRESS]));
    assert_eq!(disk(Some(SavepointHeader { egress_record_offset: 31, ..header(3) }), true, 3), (all.clone(), vec![SURVIVOR_HEADER]));
    assert_eq!(disk(Some(SavepointHeader { dlq_record_offset: 2, ..header(3) }), true, 3), (all.clone(), vec![SURVIVOR_HEADER]));
    assert_eq!(disk(Some(SavepointHeader { state_root: [9; 32], ..header(3) }), true, 3), (all, vec![SURVIVOR_HEADER]));
}

// @spec NC-GYM-CARD-PROOF-133, NC-GYM-CARD-PROOF-130
#[test]
fn with_survivor_0_no_image_file_may_exist_not_even_an_invalid_one() {
    use assertion::*;
    assert_eq!(disk(None, false, 0), (vec![SURVIVOR, NO_IMAGE], vec![]));
    assert_eq!(disk(None, true, 0), (vec![SURVIVOR, NO_IMAGE], vec![NO_IMAGE]));
    assert_eq!(disk(Some(header(1)), true, 0), (vec![SURVIVOR, NO_IMAGE], vec![SURVIVOR, NO_IMAGE]));
}

// @spec NC-GYM-CARD-PROOF-134, NC-GYM-CARD-PROOF-135, NC-GYM-CARD-PROOF-141
#[test]
fn the_next_life_must_resume_at_the_survivor_and_first_commit_the_epoch_after_it() {
    use assertion::*;
    let check = |survivor: u64, line: Option<(u64, u64)>, first: Option<u64>| {
        let line = line.map(|(epoch_id, ingress)| LifeLine { life: 1, epoch_id, ingress });
        let first = first.map(|g| toy::epoch_line(Mark::Closed, 1, &header(g)));
        names(&check_next_life(survivor, &toy::barriers(), line.as_ref(), first.as_ref()))
    };
    let both = vec![RESUMED_AT, FIRST_EPOCH];
    assert_eq!(check(3, Some((3, 75)), Some(4)), (both.clone(), vec![]));
    assert_eq!(check(0, Some((0, 0)), Some(1)), (both.clone(), vec![]));
    assert_eq!(check(3, Some((0, 0)), Some(1)), (both.clone(), both.clone()), "replayed from the first record");
    assert_eq!(check(3, Some((3, 74)), Some(4)), (both.clone(), vec![RESUMED_AT]));
    assert_eq!(check(3, Some((3, 75)), Some(5)), (both.clone(), vec![FIRST_EPOCH]));
    assert_eq!(check(6, Some((16, 150)), Some(6)), (both, vec![FIRST_EPOCH]), "nothing is left to commit after the last");
    // A condition that did not hold is not evaluated.
    assert_eq!(check(3, Some((3, 75)), None), (vec![RESUMED_AT], vec![]));
    assert_eq!(check(3, None, None), (vec![], vec![]));
    // A commit without a restore on record: where that life resumed is unknown, which is no pass.
    assert_eq!(check(3, None, Some(4)), (vec![RESUMED_AT, FIRST_EPOCH], vec![RESUMED_AT]));
}

fn life(survivor: u64, resumed_at: u64) -> LifeRecord {
    LifeRecord { plan: finish(), drawn: None, commit_kind: None, evidence: None, survivor, resumed_at }
}

// @spec NC-GYM-CARD-PROOF-137, NC-GYM-CARD-PROOF-141
#[test]
fn when_some_survivor_was_at_least_1_a_life_must_have_resumed_above_record_0() {
    assert_eq!(check_resumed(&[life(0, 0), life(0, 0)]), None);
    assert_eq!(check_resumed(&[life(0, 0), life(1, 0), life(1, 25)]).map(|c| c.failure), Some(None));
    assert!(check_resumed(&[life(0, 0), life(1, 0), life(1, 0)]).unwrap().failure.is_some());
}

// @spec NC-GYM-CARD-PROOF-111
#[test]
fn both_directories_must_have_lines_for_the_same_epochs_with_equal_offsets_and_roots() {
    let check = |edit: &dyn Fn(&mut Epochs)| {
        let mut killed = reference();
        edit(&mut killed);
        check_epochs(&reference(), &killed, &toy::barriers()).failure
    };
    assert_eq!(check(&|_| {}), None);
    assert_eq!(check(&|k| k.epochs.push(EpochLine { mark: Mark::Restored, life: 3, ..k.epochs[2].clone() })), None, "a repetition");
    assert!(check(&|k| drop(k.epochs.remove(4))).is_some());
    assert!(check(&|k| k.epochs.push(EpochLine { epoch_id: 17, ..k.epochs[5].clone() })).is_some());
    assert!(check(&|k| k.epochs[2].ingress += 1).is_some());
    assert!(check(&|k| k.epochs[2].egress += 1).is_some());
    assert!(check(&|k| k.epochs[2].dlq += 1).is_some());
    assert!(check(&|k| k.epochs[2].state_root[31] ^= 1).is_some());
    assert!(check(&|k| k.epochs.push(EpochLine { state_root: [0; 32], ..k.epochs[2].clone() })).is_some(), "a wrong repetition");
    // Both short of the same epoch: they agree, and are still not the E epochs of the stream.
    let mut short = reference();
    short.epochs.pop();
    assert!(check_epochs(&short, &short.clone(), &toy::barriers()).failure.is_some());
}

// ---------------------------------------------------------------- kill runs of the toy

fn finish() -> Plan {
    Plan { kill: None, topology: PlanTopology { partition: vec![1, 2], batch: 64, ring: 4, verify: false }, tail: Tail::default() }
}

fn plan(kill: &str) -> Plan {
    let partition = if kill.len() % 2 == 0 { vec![3] } else { vec![1, 1, 1] };
    Plan {
        kill: Some(parse_kill(kill)),
        topology: PlanTopology { partition, batch: kill.len() as u64, ring: 2, verify: true },
        tail: Tail { egress: 300 + kill.len() as u64, dlq: 77, fill_seed: 1 },
    }
}

/// What is wrong with a subject.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fault {
    None,
    /// The tick handler counts in memory.
    CountsInMemory,
    /// Every life in `killed/` removes the images first and replays from record 0.
    ForgetsTheSavepoint,
    /// The last life never ends.
    Hangs,
    /// The check of epoch 2 finds a violation.
    Violates,
    /// The evidence names a call that the commit cannot make, so that no survivor can be predicted.
    Unpredictable,
    /// The finishing life does all its work and then ends with exit 1.
    FailsAtTheEnd,
    /// The reference does.
    ReferenceFails,
    /// Something leaves a damaged `sp.a` where there must be no image.
    LeavesJunk,
    /// The lives check nothing although they were told to.
    ChecksNothing,
    /// The lives to be killed write no `life` line.
    LosesTheLifeLine,
}

struct Toy {
    stream: PathBuf,
    fault: Fault,
    /// Told to check the invariants.
    checks: bool,
    /// The predicted survivors by life, written by hand.
    predicted: Vec<u64>,
    facts: StreamFacts,
    limit: Duration,
    /// Asks for `killed/` to stay.
    keeps: bool,
    /// Directory name, life number and plan of each process asked for.
    lives: Vec<(String, Option<u64>, Plan)>,
    /// Whether each was told to check the invariants.
    checking: Vec<bool>,
    /// What egress and DLQ ended with when each process was asked for.
    ends: Vec<[Vec<u8>; 2]>,
    prepared: Vec<String>,
}

impl Toy {
    fn new(name: &str, predicted: &[u64]) -> Toy {
        Toy {
            stream: toy::run_dir(name),
            fault: Fault::None,
            checks: false,
            predicted: predicted.to_vec(),
            facts: StreamFacts { rules_version: 1, barriers: toy::barriers(), ticks: toy::ticks(), records: 151 },
            limit: Duration::from_secs(60),
            keeps: false,
            lives: Vec::new(),
            checking: Vec::new(),
            ends: Vec::new(),
            prepared: Vec::new(),
        }
    }
    fn dir(&self) -> PathBuf {
        self.stream.join("kill-toy")
    }
    fn drive(&mut self, kill: KillChoice) -> Result<KillRun, ProofError> {
        self.lives.clear();
        self.checking.clear();
        self.ends.clear();
        let spec = KillRunSpec {
            stream: self.stream.clone(),
            dir: self.dir(),
            binary: PathBuf::new(),
            kill,
            check_invariants: self.checks,
            scale: Some(Scale::Fast),
        };
        drive(&spec, self)
    }
    fn plans(&mut self, kills: &[&str]) -> KillRun {
        self.drive(KillChoice::Plans(kills.iter().map(|k| plan(k)).collect())).unwrap()
    }
    /// Lives started in `killed/`.
    fn killed_lives(&self) -> usize {
        self.lives.iter().filter(|l| l.0 == rundir::KILLED).count()
    }
}

fn name(dir: &Path) -> String {
    dir.file_name().unwrap().to_string_lossy().into_owned()
}

impl Subject for Toy {
    fn stream(&mut self) -> Result<StreamFacts, ProofError> {
        Ok(self.facts.clone())
    }
    fn time_limit(&self) -> Result<Duration, ProofError> {
        Ok(self.limit)
    }
    fn keeps_killed(&self) -> bool {
        self.keeps
    }
    fn prepare(&mut self, dir: &Path) -> Result<(), ProofError> {
        self.prepared.push(name(dir));
        std::fs::create_dir_all(dir).unwrap();
        std::fs::hard_link(self.stream.join(files::INGRESS), dir.join(files::INGRESS)).unwrap();
        Ok(())
    }
    fn draw(&mut self, seed: u64, kills: u32, life: u64, survivor: u64, timeline: &Timeline) -> (Plan, KillClass) {
        assert_eq!((timeline.epochs.len(), timeline.ticks.len(), timeline.records), (6, 18, 151));
        if life == u64::from(kills) {
            return (Plan { tail: Tail { egress: 5, dlq: 6, fill_seed: seed }, ..finish() }, KillClass::Dlq);
        }
        // Always in the interval after the survivor: a commit first, so that the survivor moves.
        let next = IDS[survivor as usize];
        let kill = if life == 1 { format!("Commit:{next}:after:-") } else { format!("Source:{next}:{}:-", survivor * 25 + seed + life) };
        (plan(&kill), KillClass::Dlq)
    }
    fn append_tail(&mut self, dir: &Path, tail: &Tail) -> Result<(), ProofError> {
        append_garbage(dir, &vec![0xEE; tail.egress as usize], &vec![0xDD; tail.dlq as usize])
    }
    fn command(&mut self, life: &LifeArgs) -> Command {
        self.lives.push((name(&life.dir), life.life, life.plan.clone()));
        self.ends.push([files::EGRESS, files::DLQ].map(|f| std::fs::read(life.dir.join(f)).unwrap_or_default()));
        self.checking.push(life.check_invariants);
        let in_killed = name(&life.dir) == rundir::KILLED;
        let refuse = match self.fault {
            Fault::Violates if in_killed => "violate 2",
            Fault::FailsAtTheEnd if in_killed => "the verdict",
            Fault::ReferenceFails if !in_killed => "the verdict",
            Fault::LosesTheLifeLine if in_killed && life.plan.kill.is_some() => "lose life",
            _ => "",
        };
        let topology = &life.plan.topology;
        ToyLife {
            life: life.life,
            kill: life.plan.kill,
            evidence: life.evidence.clone().unwrap_or_default(),
            partition: topology.partition.iter().map(|&n| n as usize).collect(),
            batch: topology.batch as usize,
            ring: topology.ring as usize,
            check: life.check_invariants && self.fault != Fault::ChecksNothing,
            counting: if self.fault == Fault::CountsInMemory { Counting::InMemory } else { Counting::InSlots },
            forget: in_killed && self.fault == Fault::ForgetsTheSavepoint,
            hang: in_killed && self.fault == Fault::Hangs && life.plan.kill.is_none(),
            refuse: refuse.into(),
            ..ToyLife::new(&life.dir)
        }
        .command()
    }
    fn epochs(&mut self, dir: &Path) -> Result<Epochs, ProofError> {
        Ok(toy::epochs(dir))
    }
    fn newest(&mut self, dir: &Path) -> Result<Option<SavepointHeader>, ProofError> {
        Ok(toy::newest(dir))
    }
    fn survivor(&mut self, _: &Kill, _: &Evidence, _: u64, _: &Timeline) -> Result<u64, ProofError> {
        if self.fault == Fault::Unpredictable {
            return Err(ProofError::new(1, "a cached commit has no call named rename"));
        }
        if self.fault == Fault::LeavesJunk {
            std::fs::write(self.dir().join(rundir::KILLED).join(files::IMAGE_A), "junk").unwrap();
        }
        Ok(self.predicted[self.killed_lives() - 1])
    }
    fn with_finish(&self, mut plans: Vec<Plan>, _: u32) -> Vec<Plan> {
        plans.push(finish());
        plans
    }
    fn resolved(&self, plan: &Plan, _: Option<&Evidence>) -> Plan {
        plan.clone()
    }
    fn kill_list(&self, lives: &[LifeRecord]) -> String {
        lives.iter().map(|l| format!("{} survivor {}\n", text(&l.plan), l.survivor)).collect()
    }
    fn result(&mut self, dir: &Path, resume: &LifeLine, checked: Option<&Checks>) -> Result<RunResult, ProofError> {
        let checked = checked.map(|checks| (checks.len(), evaluated_less(checks)));
        let mut hash = Sha256::new();
        for f in [files::EGRESS, files::DLQ] {
            hash.update(std::fs::read(dir.join(f)).unwrap());
        }
        hash.update(toy::newest(dir).map_or([0; 32], |h| h.state_root));
        let digest: [u8; 32] = hash.finalize().into();
        Ok(RunResult { digest, text: format!("start {} {}\nchecked {checked:?}\ndigest {digest:02x?}\n", resume.epoch_id, resume.ingress) })
    }
}

fn text(plan: &Plan) -> String {
    plan.kill.as_ref().map_or("finish".into(), toy::kill_text)
}

/// A kill of every class, with the survivors worked out by hand from the tables of §5.3.
const SOUND: [&str; 6] = ["Source:1:10:-", "Commit:1:2:-", "Commit:3:after:-", "Restore:3:5:-", "Dlq:15:6:40", "Tick:16:132:-"];
const SURVIVORS: [u64; 6] = [0, 0, 3, 3, 4, 5];

fn evaluated(run: &KillRun, name: &str) -> (u64, u64) {
    run.assertions.iter().find(|a| a.0 == name).map_or((0, 0), |a| (a.1, a.2))
}

// @spec NC-GYM-CARD-PROOF-105, NC-GYM-CARD-PROOF-108, NC-GYM-CARD-PROOF-110, NC-GYM-CARD-PROOF-111, NC-GYM-CARD-PROOF-134, NC-GYM-CARD-PROOF-135, NC-GYM-CARD-PROOF-136
#[test]
fn a_sound_pipeline_survives_a_kill_of_every_class_and_every_check_was_really_made() {
    let mut toy = Toy::new("sound", &SURVIVORS);
    let run = toy.plans(&SOUND);
    assert_eq!(run.end, CommandEnd::default());
    assert_eq!((run.planned, run.lives.len()), (6, 7));
    // The reference first, uninterrupted, with the engine's default topology and no tail; then the kills in order.
    let default = Plan { kill: None, topology: PlanTopology { partition: vec![3], batch: 4096, ring: 1024, verify: false }, tail: Tail::default() };
    assert_eq!(toy.lives[0], (rundir::REFERENCE.to_string(), None, default));
    for (j, kill) in SOUND.iter().enumerate() {
        assert_eq!(toy.lives[j + 1], (rundir::KILLED.to_string(), Some(j as u64), plan(kill)));
    }
    assert_eq!(toy.lives[7], (rundir::KILLED.to_string(), Some(6), finish()));
    assert_eq!(toy.lives.len(), 8);
    // `survivor` is an epoch id: that of the third epoch is 3, of the fourth 14, of the fifth 15.
    assert_eq!(run.lives.iter().map(|l| l.survivor).take(6).collect::<Vec<_>>(), [0, 0, 3, 3, 14, 15]);
    assert_eq!(run.lives.iter().map(|l| l.resumed_at).collect::<Vec<_>>(), [0, 0, 0, 0, 75, 100, 125]);
    assert_eq!(run.committed_dlq[4], 6, "the DLQ count of the fourth epoch");
    assert!(run.lives[..6].iter().all(|l| l.evidence.is_some()) && run.lives[6].evidence.is_none());
    assert!(run.lives.iter().all(|l| l.drawn.is_none()), "nothing was drawn");
    let kinds: Vec<_> = run.lives.iter().map(|l| l.commit_kind).collect();
    assert_eq!(kinds, [None, Some(CommitKind::Creation), Some(CommitKind::Cached), None, None, None, None]);
    assert!(run.summary.starts_with("start 15 125\nchecked None\n"), "the resume point of the finishing life: {}", run.summary);
    use assertion::*;
    for (name, count) in [
        (LANDED, 6),
        (SURVIVOR, 6),
        (SURVIVOR_INGRESS, 4),
        (SURVIVOR_HEADER, 4),
        (NO_IMAGE, 2),
        // Lives 1 to 6 follow a kill. Life 3 dies in its restore, life 1 before its first commit closes, and life 5
        // commits epoch 15 before it dies in the interval of 16.
        (RESUMED_AT, 5),
        (FIRST_EPOCH, 4),
        (FINISHED, 1),
        (RESUMED_ABOVE_0, 1),
        (DIGEST, 1),
        (EPOCHS, 1),
    ] {
        assert_eq!(evaluated(&run, name), (count, 0), "{name}");
    }
}

// @spec NC-GYM-CARD-PROOF-110, NC-GYM-CARD-PROOF-111, NC-GYM-CARD-PROOF-132, NC-GYM-CARD-PROOF-452
#[test]
fn a_tick_handler_that_counts_in_memory_is_caught() {
    let mut toy = Toy::new("counts-in-memory", &[2]);
    toy.fault = Fault::CountsInMemory;
    let run = toy.plans(&["Source:3:60:-"]);
    assert!(evaluated(&run, assertion::DIGEST).1 == 1 && evaluated(&run, assertion::EPOCHS).1 == 1, "{:?}", run.assertions);
    assert!(!run.end.failed.is_empty());
    // With a second kill it is caught at once, by the header of the survivor.
    toy.predicted = vec![2, 3, 3];
    // A kill run would refuse the file `toy.tsv`, which no run of the card year makes.
    std::fs::remove_dir_all(toy.dir()).unwrap();
    let run = toy.plans(&["Source:3:60:-", "Source:14:80:-", "Source:14:81:-"]);
    assert_eq!(evaluated(&run, assertion::SURVIVOR_HEADER), (2, 1), "{:?}", run.assertions);
    assert_eq!(toy.killed_lives(), 2, "no life after the failed check");
}

// @spec NC-GYM-CARD-PROOF-134, NC-GYM-CARD-PROOF-135, NC-GYM-CARD-PROOF-137
#[test]
fn a_recovery_that_replays_from_record_0_is_caught_although_its_digest_is_right() {
    let mut toy = Toy::new("forgets", &[2]);
    toy.fault = Fault::ForgetsTheSavepoint;
    let run = toy.plans(&["Source:3:60:-"]);
    assert_eq!(evaluated(&run, assertion::DIGEST), (1, 0));
    assert_eq!(evaluated(&run, assertion::RESUMED_AT), (1, 1));
    assert_eq!(evaluated(&run, assertion::FIRST_EPOCH), (1, 1));
    assert_eq!(evaluated(&run, assertion::RESUMED_ABOVE_0), (1, 1));
    assert!(!run.end.failed.is_empty());
}

// @spec NC-GYM-CARD-PROOF-703
#[test]
fn a_life_killed_after_its_restore_that_left_no_life_line_fails_the_run_although_it_committed_nothing() {
    // The first life, one that resumes and commits nothing, and one killed as its restore ends.
    for (kills, survivors, stopped_at) in [
        (vec!["Source:1:10:-"], vec![0], 1),
        (vec!["Restore:0:3:-", "Source:1:11:-", "Source:1:12:-"], vec![0, 0, 0], 2),
        (vec!["Restore:0:after:-"], vec![0], 1),
    ] {
        let mut toy = Toy::new("no-life-line", &survivors);
        toy.fault = Fault::LosesTheLifeLine;
        let run = toy.plans(&kills);
        assert_eq!(evaluated(&run, assertion::RESUMED_AT), (1, 1), "{kills:?}: {:?}", run.assertions);
        assert_eq!(evaluated(&run, assertion::LANDED), (stopped_at, 0), "{kills:?}");
        assert!(run.end.failed.iter().any(|f| f.contains("no line")), "{:?}", run.end.failed);
    }
    // One that died in its restore owes no line.
    let mut toy = Toy::new("no-life-line", &[0]);
    toy.fault = Fault::LosesTheLifeLine;
    let run = toy.plans(&["Restore:0:3:-"]);
    assert_eq!(run.end, CommandEnd::default(), "{:?}", run.end.failed);
}

// @spec NC-GYM-CARD-PROOF-130
#[test]
fn a_survivor_other_than_the_predicted_one_fails_the_run_and_the_list_shows_the_prediction() {
    let mut toy = Toy::new("mispredicted", &[1]);
    let run = toy.plans(&["Source:3:60:-"]);
    assert_eq!(evaluated(&run, assertion::SURVIVOR), (1, 1));
    assert_eq!(run.lives[0].survivor, 1);
    assert!(!run.end.failed.is_empty());
}

// @spec NC-GYM-CARD-PROOF-551, NC-GYM-CARD-PROOF-552, NC-GYM-CARD-PROOF-452
#[test]
fn evidence_of_a_call_the_commit_cannot_make_is_a_failed_check_and_not_a_kill_that_did_not_land() {
    let mut toy = Toy::new("unpredictable", &[]);
    toy.fault = Fault::Unpredictable;
    let run = toy.plans(&["Source:3:60:-", "Source:14:80:-"]);
    assert_eq!(evaluated(&run, assertion::LANDED), (0, 0), "neither landed nor not landed");
    assert_eq!(run.unjudged, Some(0));
    assert!(!run.end.failed.iter().any(|f| f.contains("did not land")), "{:?}", run.end.failed);
    assert_eq!(evaluated(&run, assertion::SURVIVOR), (1, 1));
    assert!(run.end.failed.iter().any(|f| f.contains("no call named rename")), "{:?}", run.end.failed);
    assert_eq!(toy.killed_lives(), 1);
}

// @spec NC-GYM-CARD-PROOF-101
#[test]
fn the_garbage_tails_are_at_the_end_of_both_sinks_when_a_life_starts_the_first_life_included() {
    let mut toy = Toy::new("tails", &[0, 2]);
    let run = toy.plans(&["Source:1:10:-", "Source:3:60:-"]);
    assert!(run.end.failed.is_empty(), "{:?}", run.end.failed);
    assert_eq!(toy.ends[0], [vec![], vec![]], "none for the reference");
    let tail = |j: usize| [vec![0xEE; toy.lives[j].2.tail.egress as usize], vec![0xDD; toy.lives[j].2.tail.dlq as usize]];
    assert_eq!(toy.ends[1], tail(1), "the first life finds nothing else");
    assert_eq!(tail(1).map(|t| t.len()), [313, 77]);
    for (found, garbage) in toy.ends[2].iter().zip(tail(2)) {
        assert!(!garbage.is_empty() && found.ends_with(&garbage));
    }
}

// @spec NC-GYM-CARD-PROOF-101
#[test]
fn garbage_is_appended_and_overwrites_nothing() {
    let dir = toy::scratch("garbage");
    append_garbage(&dir, b"abc", b"").unwrap();
    append_garbage(&dir, b"de", b"xyz").unwrap();
    assert_eq!(std::fs::read(dir.join(files::EGRESS)).unwrap(), b"abcde");
    assert_eq!(std::fs::read(dir.join(files::DLQ)).unwrap(), b"xyz");
}

// @spec NC-GYM-CARD-PROOF-094, NC-GYM-CARD-PROOF-555
#[test]
fn a_tick_that_host_validation_rejects_is_not_among_the_targets_of_a_tick_kill() {
    let dir = toy::run_dir("tick-targets");
    // The stream has a malformed TICK at 61; the TICK at 15 gets a payload its CRC does not cover.
    let path = dir.join(files::INGRESS);
    assert_eq!(accepted_ticks(&path).unwrap(), (toy::ticks(), 151));
    assert!(toy::ticks().contains(&15) && !toy::ticks().contains(&61));
    let mut bytes = std::fs::read(&path).unwrap();
    bytes[15 * 128 + 100] ^= 1;
    std::fs::write(&path, bytes).unwrap();
    let want: Vec<u64> = toy::ticks().into_iter().filter(|&p| p != 15).collect();
    assert_eq!(accepted_ticks(&path).unwrap(), (want, 151));
}

// @spec NC-GYM-CARD-PROOF-196, NC-GYM-CARD-PROOF-554
#[test]
fn the_epochs_checked_by_all_lives_count_together_and_a_violation_found_before_a_kill_is_not_lost() {
    let mut toy = Toy::new("violates", &[2]);
    (toy.fault, toy.checks) = (Fault::Violates, true);
    let run = toy.plans(&["Source:3:60:-"]);
    assert_eq!(evaluated(&run, assertion::LANDED), (1, 0));
    // The killed life checked 1 and 2, the finishing one the rest; the reference is told to check nothing.
    assert_eq!(run.checked, IDS);
    assert_eq!(toy.checking, [false, true, true]);
    // V14 was skipped at epoch 2, by the killed life, and V18 there and at 14, by the finishing one.
    assert!(run.summary.contains("checked Some((6, [(\"V14\", 5), (\"V18\", 4)]))"), "{}", run.summary);
    assert!(run.end.failed.iter().any(|f| f.contains("epoch 2")), "{:?}", run.end.failed);
}

// @spec NC-GYM-CARD-PROOF-196, NC-GYM-CARD-PROOF-554
#[test]
fn an_invariant_counts_as_evaluated_at_an_epoch_when_any_life_evaluated_it_there_and_a_skip_without_a_check_counts_nothing() {
    let mut all = Checks::new();
    add_checks(&mut all, "skipped epoch 1: V14, V18\nchecked epoch 1\nchecked epoch 2\nskipped epoch 3: V18\n");
    assert_eq!(evaluated_less(&all), [("V14".to_owned(), 1), ("V18".to_owned(), 1)]);
    add_checks(&mut all, "skipped epoch 1: V18, recon_breaks\nchecked epoch 1\nskipped epoch 2: V18\nchecked epoch 2\n");
    assert_eq!(all.keys().copied().collect::<Vec<_>>(), [1, 2], "epoch 3 was not checked");
    assert_eq!(evaluated_less(&all), [("V18".to_owned(), 1)]);
}

// @spec NC-GYM-CARD-PROOF-125, NC-GYM-CARD-PROOF-129, NC-GYM-CARD-PROOF-452, NC-GYM-CARD-PROOF-114
#[test]
fn a_kill_that_cannot_land_fails_the_run_starts_no_further_life_and_keeps_both_directories() {
    // The second plan aims at an epoch that is committed by then; that life finishes the stream and exits 0.
    let mut toy = Toy::new("not-landed", &[3, 3, 3]);
    let run = toy.plans(&["Source:14:80:-", "Commit:2:3:-", "Source:14:81:-"]);
    assert_eq!(evaluated(&run, assertion::LANDED), (2, 1));
    assert!(run.end.failed.iter().any(|f| f.contains("did not land")), "{:?}", run.end.failed);
    assert_eq!((run.planned, toy.lives.len()), (3, 3), "the reference and two lives");
    assert!(toy.dir().join(rundir::REFERENCE).join(files::EGRESS).exists() && toy.dir().join(rundir::KILLED).join(files::EGRESS).exists());
}

// @spec NC-GYM-CARD-PROOF-115, NC-GYM-CARD-PROOF-109, NC-GYM-CARD-PROOF-136
#[test]
fn a_life_past_its_time_limit_is_killed_with_its_children_and_fails_the_run() {
    let mut toy = Toy::new("hangs", &[0]);
    toy.fault = Fault::Hangs;
    toy.limit = Duration::from_secs(5);
    let run = toy.plans(&["Source:1:10:-"]);
    assert_eq!(evaluated(&run, assertion::FINISHED), (1, 1));
    assert!(run.end.failed.iter().any(|f| f.contains("time")), "{:?}", run.end.failed);
    let pid = std::fs::read_to_string(toy.dir().join(rundir::KILLED).join("grandchild")).unwrap();
    // The signal is sent, but on a busy machine the child gets processor time to die only later.
    let state = || std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
    let gone = || state().is_empty() || state().contains(") Z");
    assert!((0..1_000).any(|_| gone() || {
        std::thread::sleep(Duration::from_millis(10));
        false
    }), "the life's child outlived it: {}", state());
}

// @spec NC-GYM-CARD-PROOF-115, NC-GYM-CARD-PROOF-127
#[test]
fn the_end_of_a_life_is_told_apart_by_signal_exit_code_and_time_limit() {
    let dir = toy::run_dir("ends");
    let sh = |script: &str, limit: u64| {
        let mut c = Command::new("sh");
        c.args(["-c", script]);
        run_life(&mut c, &dir, Duration::from_secs(limit)).unwrap()
    };
    assert_eq!(sh("echo why >&2; exit 74", 30), (Ended::Exit(74), "why\n".to_string()));
    assert_eq!(sh("kill -9 $$", 30).0, Ended::Signal(9));
    assert_eq!(sh("kill -15 $$", 30).0, Ended::Signal(15));
    assert_eq!(sh("sleep 600", 1).0, Ended::TimedOut);
}

// @spec NC-GYM-CARD-PROOF-112, NC-GYM-CARD-PROOF-450, NC-GYM-CARD-PROOF-454, NC-GYM-CARD-PROOF-113, NC-GYM-CARD-PROOF-106, NC-GYM-CARD-PROOF-451
#[test]
fn a_passed_run_keeps_its_evidence_files_alone_and_changes_nothing_outside_its_directory() {
    let mut toy = Toy::new("files", &SURVIVORS);
    let stream = toy.stream.clone();
    std::fs::create_dir_all(toy.dir().join("reference")).unwrap();
    std::fs::write(rundir::life_path(&toy.dir(), 77), "from an earlier run").unwrap();
    std::fs::write(stream.join(files::EGRESS), "a finished run's egress").unwrap();
    let outside = || {
        let mut found: Vec<PathBuf> = std::fs::read_dir(&stream).unwrap().map(|e| e.unwrap().path()).collect();
        found.sort();
        found.into_iter().map(|p| (name(&p), std::fs::read(&p).unwrap_or_default())).collect::<Vec<_>>()
    };
    let before = outside();
    let run = toy.plans(&SOUND);
    assert!(run.end.failed.is_empty(), "{:?}", run.end.failed);
    assert_eq!(outside(), before);
    let mut left: Vec<String> = std::fs::read_dir(toy.dir()).unwrap().map(|e| name(&e.unwrap().path())).collect();
    left.sort();
    let mut want: Vec<String> = (0..6).map(|j| format!("life-{j}.tsv")).chain(["digest.txt".into(), "kills.txt".into()]).collect();
    want.sort();
    assert_eq!(left, want);
    assert_eq!(toy.prepared, [rundir::REFERENCE, rundir::KILLED]);
    let read = |f: &str| std::fs::read_to_string(toy.dir().join(f)).unwrap();
    assert_eq!(read(rundir::KILLS), toy.kill_list(&run.lives));
    assert_eq!(read(rundir::DIGEST), format!("{}{}", read(rundir::KILLS), run.summary));
    assert!(run.summary.lines().last().unwrap().starts_with("digest "));
    assert_eq!(read(rundir::KILLS).lines().count(), 7, "one line for each life");
}

// @spec NC-GYM-CARD-PROOF-108, NC-GYM-CARD-PROOF-446, NC-GYM-CARD-PROOF-101
#[test]
fn a_seeded_run_plans_each_life_on_the_survivor_before_it_and_finishes_with_the_drawn_last_plan() {
    let mut toy = Toy::new("seeded", &[0, 1, 1]);
    let run = toy.drive(KillChoice::Seeded { seed: 4, kills: 3 }).unwrap();
    assert!(run.end.failed.is_empty(), "{:?}", run.end.failed);
    let kills: Vec<_> = toy.lives.iter().filter(|l| l.0 == rundir::KILLED).map(|l| (l.1, text(&l.2))).collect();
    let want = ["Source:1:4:-", "Commit:1:after:-", "Source:2:31:-", "finish"];
    assert_eq!(kills, want.iter().enumerate().map(|(j, k)| (Some(j as u64), k.to_string())).collect::<Vec<_>>());
    assert_eq!(toy.lives[4].2.tail, Tail { egress: 5, dlq: 6, fill_seed: 4 });
    assert!(toy.ends[4][0].ends_with(&[0xEE; 5]) && toy.ends[4][1].ends_with(&[0xDD; 6]), "the tails of the finishing life");
    assert!(run.lives.iter().all(|l| l.drawn == Some(KillClass::Dlq)));
}

// @spec NC-GYM-CARD-PROOF-104, NC-GYM-CARD-PROOF-103
#[test]
fn a_kill_run_over_a_stream_without_a_barrier_or_with_no_kill_is_a_usage_error_before_anything_is_made() {
    let mut toy = Toy::new("usage", &[]);
    assert_eq!(toy.drive(KillChoice::Seeded { seed: 1, kills: 0 }).unwrap_err().exit, 64);
    toy.facts.barriers.clear();
    assert_eq!(toy.drive(KillChoice::Seeded { seed: 1, kills: 1 }).unwrap_err().exit, 64);
    assert_eq!(toy.drive(KillChoice::Plans(vec![plan("Source:1:0:-")])).unwrap_err().exit, 64);
    assert!(toy.lives.is_empty() && !toy.dir().exists());
}

// @spec NC-GYM-CARD-PROOF-623
#[test]
fn a_passed_run_that_is_asked_to_leaves_its_killed_directory_whole_and_removes_the_reference() {
    let mut toy = Toy::new("keeps", &[2]);
    toy.keeps = true;
    let run = toy.plans(&["Source:3:60:-"]);
    assert_eq!(run.end, CommandEnd::default());
    let killed = toy.dir().join(rundir::KILLED);
    assert!(!toy.dir().join(rundir::REFERENCE).exists());
    for file in [files::INGRESS, files::EGRESS, files::DLQ, files::IMAGE_A, files::IMAGE_B] {
        assert!(killed.join(file).exists(), "{file}");
    }
    assert_eq!(toy::newest(&killed).map(|h| h.epoch_id), Some(IDS[5]));
}

// @spec NC-GYM-CARD-PROOF-665, NC-GYM-CARD-PROOF-623, NC-GYM-CARD-PROOF-116
#[test]
fn a_life_limit_that_a_case_demands_takes_the_place_of_that_of_the_scale() {
    let spec = |scale| KillRunSpec {
        stream: PathBuf::new(),
        dir: PathBuf::new(),
        binary: PathBuf::new(),
        kill: KillChoice::Seeded { seed: 1, kills: 1 },
        check_invariants: false,
        scale: Some(scale),
    };
    let hour = Demands { life_limit: Some(Duration::from_secs(3_600)), ..Demands::default() };
    for scale in [Scale::Fast, Scale::Long] {
        let limit = |demands| CardYear::with(&spec(scale), demands).time_limit().unwrap();
        assert_eq!(limit(hour), Duration::from_secs(3_600));
        assert_eq!(limit(Demands::default()), rundir::life_time_limit(Some(scale)).unwrap());
    }
    for asked in [Demands::default(), Demands { oracle: true, ..hour }, Demands { keep_killed: true, ..hour }] {
        let subject = CardYear::with(&spec(Scale::Long), asked);
        assert_eq!((subject.keeps_killed(), subject.demands), (asked.keep_killed, asked));
    }
}

// @spec NC-GYM-CARD-PROOF-116, NC-GYM-CARD-PROOF-117
#[test]
fn a_life_has_300_seconds_of_quiet_at_scale_fast_and_the_conformance_limit_from_the_command() {
    assert_eq!(rundir::life_time_limit(Some(Scale::Fast)).unwrap(), Duration::from_secs(300));
    assert_eq!(rundir::life_time_limit(None).unwrap(), nc_conformance::cell::time_limit().unwrap());
}

// @spec NC-GYM-CARD-PROOF-448, NC-GYM-CARD-PROOF-449
#[test]
fn a_kill_run_is_named_by_seed_and_count_or_by_the_hash_of_its_plans() {
    let dir = Path::new("d");
    assert_eq!(rundir::seeded_kill_dir(dir, u64::MAX, 25), dir.join("kill-18446744073709551615-25"));
    let plans = [plan("Source:1:0:-"), finish()];
    let hash = Sha256::digest(format!("{}\n{}\n", plans[0], plans[1]));
    let digits: String = hash[..8].iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(rundir::planned_kill_dir(dir, &plans), dir.join(format!("kill-at-{digits}")));
}

// @spec NC-GYM-CARD-PROOF-107
#[test]
fn a_run_directory_over_a_stream_shares_the_ingress_and_owns_its_manifest() {
    use std::os::unix::fs::MetadataExt;
    let from = toy::run_dir("link-from");
    std::fs::write(from.join(files::MANIFEST), "manifest text").unwrap();
    let to = toy::scratch("link-to").join("reference");
    rundir::link_stream(&from, &to).unwrap();
    let inode = |d: &Path, f: &str| std::fs::metadata(d.join(f)).unwrap().ino();
    assert_eq!(inode(&from, files::INGRESS), inode(&to, files::INGRESS));
    assert_ne!(inode(&from, files::MANIFEST), inode(&to, files::MANIFEST));
    assert_eq!(std::fs::read(to.join(files::MANIFEST)).unwrap(), b"manifest text");
}

// @spec NC-GYM-CARD-PROOF-136, NC-GYM-CARD-PROOF-109, NC-GYM-CARD-PROOF-114
#[test]
fn a_finishing_life_that_did_all_its_work_and_whose_verdict_is_no_pass_fails_the_run() {
    let mut toy = Toy::new("fails-at-the-end", &[2]);
    toy.fault = Fault::FailsAtTheEnd;
    let run = toy.plans(&["Source:3:60:-"]);
    assert_eq!(evaluated(&run, assertion::LANDED), (1, 0));
    assert_eq!(evaluated(&run, assertion::FINISHED), (1, 1));
    assert!(!run.end.failed.is_empty() && toy.dir().join(rundir::KILLED).exists());
}

// @spec NC-GYM-CARD-PROOF-105
#[test]
fn a_reference_that_did_not_pass_is_compared_with_nothing() {
    let mut toy = Toy::new("reference-fails", &[2]);
    toy.fault = Fault::ReferenceFails;
    let run = toy.plans(&["Source:3:60:-"]);
    assert!(run.end.failed.iter().any(|f| f.contains("reference")), "{:?}", run.end.failed);
    assert_eq!((toy.killed_lives(), run.planned, run.lives.len()), (0, 1, 0));
}

// @spec NC-GYM-CARD-PROOF-133
#[test]
fn a_damaged_image_file_after_a_kill_with_survivor_0_fails_the_run() {
    let mut toy = Toy::new("junk", &[0]);
    toy.fault = Fault::LeavesJunk;
    let run = toy.plans(&["Source:1:10:-"]);
    assert_eq!((evaluated(&run, assertion::SURVIVOR), evaluated(&run, assertion::NO_IMAGE)), ((1, 0), (1, 1)));
    assert_eq!(toy.killed_lives(), 1);
}

// @spec NC-GYM-CARD-PROOF-135, NC-GYM-CARD-PROOF-553
#[test]
fn a_line_that_a_life_marked_restored_is_not_taken_for_its_first_commit() {
    // Killed at the closing call: epoch 3 is on disk without a line, and the next life writes it as `restored`.
    let mut toy = Toy::new("restored-first", &[3]);
    let run = toy.plans(&["Commit:3:10:-"]);
    assert_eq!(run.end, CommandEnd::default());
    assert_eq!(evaluated(&run, assertion::FIRST_EPOCH), (1, 0));
}

// @spec NC-GYM-CARD-PROOF-196, NC-GYM-CARD-PROOF-136
#[test]
fn a_kill_run_passes_when_its_lives_checked_every_epoch_between_them_though_the_finishing_life_exits_2() {
    let mut toy = Toy::new("checked-between-them", &[2]);
    toy.checks = true;
    let run = toy.plans(&["Source:3:60:-"]);
    assert_eq!((run.end.clone(), run.checked.as_slice()), (CommandEnd::default(), &IDS[..]));
    assert_eq!((evaluated(&run, assertion::FINISHED), evaluated(&run, assertion::DIGEST)), ((1, 0), (1, 0)));
}

// @spec NC-GYM-CARD-PROOF-195, NC-GYM-CARD-PROOF-554, NC-GYM-CARD-PROOF-114
#[test]
fn a_kill_run_whose_lives_reported_fewer_epochs_than_the_stream_has_is_incomplete_and_keeps_its_directories() {
    let mut toy = Toy::new("checks-nothing", &[2]);
    (toy.fault, toy.checks) = (Fault::ChecksNothing, true);
    let run = toy.plans(&["Source:3:60:-"]);
    assert!(run.end.failed.is_empty() && !run.end.unavailable.is_empty(), "{:?}", run.end);
    assert!(run.checked.is_empty() && toy.dir().join(rundir::KILLED).exists());
}

// @spec NC-GYM-CARD-PROOF-130, NC-GYM-CARD-PROOF-131, NC-GYM-CARD-PROOF-132, NC-GYM-CARD-PROOF-133
#[test]
fn the_check_that_other_suites_share_judges_a_run_directory_against_a_reference() {
    let dir = toy::run_dir("shared-check");
    let empty = |reference: &Epochs, survivor| check_survivor(&dir, reference, survivor).unwrap().is_empty();
    assert!(empty(&reference(), 0) && !empty(&reference(), 1));
    std::fs::write(dir.join(files::IMAGE_B), "junk").unwrap();
    assert!(!empty(&reference(), 0), "a file that is no image");
    std::fs::remove_file(dir.join(files::IMAGE_B)).unwrap();
    toy::run(&ToyLife { stop_at: Some(14), ..ToyLife::new(&dir) }).report.unwrap();
    let lines = toy::epochs(&dir);
    assert!(empty(&lines, 14) && !empty(&lines, 3) && !empty(&lines, 0));
    let edits: [fn(&mut EpochLine); 4] = [|e| e.ingress += 1, |e| e.egress += 1, |e| e.dlq += 1, |e| e.state_root[0] ^= 1];
    for edit in edits {
        let mut other = lines.clone();
        edit(&mut other.epochs[3]);
        assert!(!empty(&other, 14));
    }
    assert!(!empty(&Epochs { epochs: lines.epochs[..3].to_vec(), ..lines }, 14), "no line to compare with");
}

// @spec NC-GYM-CARD-PROOF-101
#[test]
fn the_card_year_appends_the_bytes_the_schedule_derives_from_the_plan() {
    let dir = toy::scratch("card-year-tail");
    let spec = KillRunSpec {
        stream: dir.clone(),
        dir: dir.join("kill"),
        binary: "card-year".into(),
        kill: KillChoice::Seeded { seed: 1, kills: 1 },
        check_invariants: false,
        scale: None,
    };
    let tail = Tail { egress: 311, dlq: 45, fill_seed: 0x9f3c_61d2_a7b8_0e14 };
    CardYear::new(&spec).append_tail(&dir, &tail).unwrap();
    let (egress, dlq) = super::super::schedule::tail_bytes(&tail);
    assert_eq!((egress.len(), dlq.len()), (311, 45));
    assert!(std::fs::read(dir.join(files::EGRESS)).unwrap() == egress && std::fs::read(dir.join(files::DLQ)).unwrap() == dlq);
}

// @spec NC-GYM-CARD-PROOF-108
#[test]
fn a_plan_to_finish_before_the_last_one_is_refused_since_the_kills_after_it_would_never_be_made() {
    let mut toy = Toy::new("early-finish", &[2]);
    let plans = vec![finish(), plan("Source:3:60:-")];
    assert_eq!(toy.drive(KillChoice::Plans(plans)).unwrap_err().exit, 64);
    assert!(toy.lives.is_empty());
}
