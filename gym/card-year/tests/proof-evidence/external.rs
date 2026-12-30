// lane: proof-evidence
//! `attack external`: the rules of a run over lives that a table scripts, then real processes.

use super::{scratch, write};
use nc_gym_card::proof::epochs::{EpochLine, Epochs, LifeLine, Mark};
use nc_gym_card::proof::external::*;
use nc_gym_card::proof::scale::FLOORS;
use nc_gym_card::proof::{external, ProofError, Scale, Suite, SuiteContext};
use nc_gym_card::run::files;
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

const SCALES: [Scale; 3] = [Scale::Fast, Scale::Release, Scale::Long];

/// The barrier list of the scripted stream; a mutated stream has gaps in its epoch ids.
const IDS: [u64; 6] = [1, 2, 4, 7, 8, 9];

fn line(mark: Mark, life: u64, nth: usize) -> EpochLine {
    let n = nth as u64 + 1;
    EpochLine { mark, life, epoch_id: IDS[nth], ingress: 100 * n, egress: 10 * n, dlq: n, state_root: [n as u8; 32], header: [0; 128] }
}

fn reference() -> Reference {
    let epochs = Epochs {
        applied: Vec::new(),
        lives: vec![LifeLine { life: 0, epoch_id: 0, ingress: 0 }],
        epochs: (0..IDS.len()).map(|n| line(Mark::Closed, 0, n)).collect(),
    };
    Reference { epochs, digest: "ab".repeat(32), wall: Duration::from_millis(80) }
}

/// What a scripted life does before its kill.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    /// Dies before its restore ends.
    BeforeRestore,
    /// Restores, commits this many epochs and dies.
    Commits(usize),
    /// Has finished the stream when the kill comes.
    TooLate,
    /// Has ended with an error when the kill comes.
    Fails,
}
use Step::*;

/// What is wrong with the scripted pipeline.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fault {
    None,
    /// Every life ignores the savepoint and replays from record 0.
    Replays,
    /// The first epoch a resumed life commits is left out of its evidence.
    SkipsAnEpoch,
    /// One of the four fields of the surviving header is wrong.
    Header(usize),
    /// The images are there and none is valid.
    InvalidImages,
    /// The images are gone after the second kill, though an epoch was committed.
    LosesTheImages,
    /// The last life ends without reaching END_OF_STREAM.
    NeverEnds,
    /// The last life ends with other outputs.
    OtherDigest,
    /// The last life leaves no trace of a restore.
    NoLifeLine,
    /// The images cannot be read after the third kill.
    Unreadable,
}

struct Script {
    steps: Vec<Step>,
    next: usize,
    fault: Fault,
    /// Epochs on disk.
    committed: usize,
    epochs: Epochs,
    delays: Vec<Duration>,
    clears: usize,
    finished: usize,
}

impl Script {
    /// Repeats its steps for as long as it is asked.
    fn new(steps: &[Step], fault: Fault) -> Script {
        Script { steps: steps.to_vec(), next: 0, fault, committed: 0, epochs: Epochs::default(), delays: vec![], clears: 0, finished: 0 }
    }
    fn life(&mut self, commits: usize) {
        let life = self.epochs.lives.len() as u64;
        let from = if self.fault == Fault::Replays { 0 } else { self.committed };
        let (epoch_id, ingress) = if from == 0 { (0, 0) } else { (IDS[from - 1], 100 * from as u64) };
        self.epochs.lives.push(LifeLine { life, epoch_id, ingress });
        let to = (from + commits).min(IDS.len());
        let skipped = usize::from(self.fault == Fault::SkipsAnEpoch && from > 0);
        self.epochs.epochs.extend((from + skipped..to).map(|n| line(Mark::Closed, life, n)));
        self.committed = to.max(self.committed);
    }
}

impl Lives for Script {
    fn kill_after(&mut self, delay: Duration) -> Result<Ending, ProofError> {
        self.delays.push(delay);
        let step = self.steps[self.next % self.steps.len()];
        self.next += 1;
        Ok(match step {
            BeforeRestore => Ending::Killed,
            Commits(n) => {
                self.life(n);
                Ending::Killed
            }
            TooLate => {
                self.life(IDS.len());
                Ending::Finished
            }
            Fails => Ending::Failed("exit 65".into()),
        })
    }
    fn on_disk(&mut self) -> Result<OnDisk, ProofError> {
        if self.fault == Fault::Unreadable && self.next == 3 {
            return Err(ProofError::new(65, "epochs.tsv: line 7 is malformed"));
        }
        if self.fault == Fault::InvalidImages {
            return Ok(OnDisk::Invalid("sp.a: a wrong root".into()));
        }
        if self.committed == 0 || (self.fault == Fault::LosesTheImages && self.next >= 2) {
            return Ok(OnDisk::Nothing);
        }
        let l = line(Mark::Closed, 0, self.committed - 1);
        let off = |field| u64::from(self.fault == Fault::Header(field));
        let mut state_root = l.state_root;
        state_root[31] ^= off(3) as u8;
        Ok(OnDisk::Image { epoch_id: l.epoch_id, ingress: l.ingress + off(0), egress: l.egress + off(1), dlq: l.dlq + off(2), state_root })
    }
    fn epochs(&mut self) -> Result<Epochs, ProofError> {
        Ok(self.epochs.clone())
    }
    fn clear(&mut self) -> Result<(), ProofError> {
        (self.committed, self.epochs) = (0, Epochs::default());
        self.clears += 1;
        Ok(())
    }
    fn finish(&mut self) -> Result<Result<String, String>, ProofError> {
        self.finished += 1;
        if self.fault != Fault::NoLifeLine {
            self.life(IDS.len());
        }
        Ok(match self.fault {
            Fault::NeverEnds => Err("exit 1".into()),
            Fault::OtherDigest => Ok("cd".repeat(32)),
            _ => Ok("ab".repeat(32)),
        })
    }
}

fn case() -> ExternalCase {
    ExternalCase { stream: "dense", run: 1, seed: 7 }
}

fn run(steps: &[Step], fault: Fault) -> (RunResult, Script) {
    let mut script = Script::new(steps, fault);
    let result = drive(&case(), &reference(), &mut script);
    (result, script)
}

/// Evaluations and failures of an assertion; none when it was never entered.
fn count(result: &RunResult, assertion: &str) -> (u64, u64) {
    result.assertions.get(assertion).map_or((0, 0), |a| (a.evaluated, a.failed))
}

/// The assertions that failed.
fn failed(result: &RunResult) -> BTreeSet<&'static str> {
    result.assertions.iter().filter(|(_, a)| a.failed > 0).map(|(name, _)| *name).collect()
}

// ---- The plan of the suite ----------------------------------------------------------------------

// @spec NC-GYM-CARD-PROOF-359
#[test]
fn every_scale_makes_two_runs_of_ten_kills_over_hostile_and_over_dense() {
    for scale in SCALES {
        let all = cases(scale);
        let runs: Vec<(&str, u32)> = all.iter().map(|c| (c.stream, c.run)).collect();
        assert_eq!(runs, [("hostile", 1), ("hostile", 2), ("dense", 1), ("dense", 2)]);
        assert_eq!(all.iter().map(|c| c.seed).collect::<BTreeSet<_>>().len(), 4, "a run that repeats another's delays adds nothing");
        assert_eq!(all.iter().map(ExternalCase::id).collect::<Vec<_>>(), ["hostile-1", "hostile-2", "dense-1", "dense-2"]);
    }
    let (result, script) = run(&[Commits(1), BeforeRestore], Fault::None);
    assert_eq!((result.planned, result.landed, result.drawn), (10, 10, 10));
    assert_eq!((script.delays.len(), script.finished), (10, 1));
}

// @spec NC-GYM-CARD-PROOF-360
#[test]
fn the_delays_of_a_seed_repeat_and_lie_below_the_length_of_the_uninterrupted_run() {
    let wall = Duration::from_millis(80);
    let draw = |seed| Delays::new(seed, wall).take(1_000).collect::<Vec<_>>();
    let delays = draw(7);
    assert_eq!(delays, draw(7));
    assert_ne!(delays, draw(8));
    assert!(delays.iter().all(|d| *d < wall));
    // They cover the run: some fall into each tenth of it.
    let tenths: BTreeSet<u128> = delays.iter().map(|d| d.as_nanos() * 10 / wall.as_nanos()).collect();
    assert_eq!(tenths, (0..10).collect());
    // A run too short to be measured is killed at once, and nothing divides by its length.
    assert_eq!(Delays::new(7, Duration::ZERO).next(), Some(Duration::ZERO));
    // The run uses them, in order, and none for the last life.
    let (_, script) = run(&[Commits(1), TooLate], Fault::None);
    assert_eq!(script.delays, Delays::new(case().seed, reference().wall).take(script.delays.len()).collect::<Vec<_>>());
}

// ---- One run, scripted --------------------------------------------------------------------------

// @spec NC-GYM-CARD-PROOF-361
#[test]
fn a_kill_that_came_too_late_does_not_land_and_the_run_goes_on_from_an_empty_directory() {
    let (result, script) = run(&[Commits(2), TooLate], Fault::None);
    assert_eq!((result.planned, result.landed, result.drawn), (10, 10, 19));
    assert_eq!(script.clears, 9, "one for each kill that came too late");
    assert_eq!(result.failures, Vec::<String>::new());
}

// The line speaks of a life that has ended. One that ended with an error before its kill is a failure of the
// run and not a late kill: drawing again would remove the evidence.
// @spec NC-GYM-CARD-PROOF-361, NC-GYM-CARD-PROOF-369
#[test]
fn a_life_that_failed_before_its_kill_fails_the_run_and_nothing_is_removed() {
    let (result, script) = run(&[Commits(2), Fails], Fault::None);
    assert_eq!((result.landed, result.drawn, script.clears, script.finished), (1, 2, 0, 0));
    assert!(result.failures.iter().any(|f| f.contains("exit 65")), "{:?}", result.failures);
}

// @spec NC-GYM-CARD-PROOF-362
#[test]
fn a_run_fails_after_ten_times_its_planned_number_of_draws() {
    let (result, script) = run(&[TooLate], Fault::None);
    assert_eq!((result.planned, result.landed, result.drawn), (10, 0, 100));
    assert_eq!(count(&result, KILLS_LANDED), (1, 1));
    assert_eq!(script.finished, 0);
    // The hundredth draw may still land the tenth kill.
    let mut steps = vec![TooLate; 90];
    steps.extend([Commits(1); 10]);
    let (result, _) = run(&steps, Fault::None);
    assert_eq!((result.landed, result.drawn), (10, 100));
    assert_eq!(count(&result, KILLS_LANDED), (1, 0));
    assert_eq!(result.failures, Vec::<String>::new());
}

// Two kills before the first commit, then lives that commit one epoch each, one that dies before its restore.
// @spec NC-GYM-CARD-PROOF-363, NC-GYM-CARD-PROOF-364, NC-GYM-CARD-PROOF-365, NC-GYM-CARD-PROOF-366, NC-GYM-CARD-PROOF-367
#[test]
fn each_assertion_of_a_right_run_is_evaluated_in_exactly_the_cases_that_meet_its_condition() {
    let steps = [Commits(0), Commits(0), Commits(1), BeforeRestore, Commits(1), Commits(0), Commits(1), Commits(0), Commits(1), BeforeRestore];
    let (result, _) = run(&steps, Fault::None);
    assert_eq!(result.failures, Vec::<String>::new());
    // Lives 2 to 11 follow a kill, the last one included; two of the ten died before their restore ended.
    assert_eq!(count(&result, RESUME_POINT), (8, 0));
    // The eight kills from the third on had a survivor.
    assert_eq!(count(&result, SURVIVOR_HEADER), (8, 0));
    // Four killed lives committed, and the last one.
    assert_eq!(count(&result, NEXT_EPOCH), (5, 0));
    for once in [KILLS_LANDED, PAST_FIRST_COMMIT, FINISHED] {
        assert_eq!(count(&result, once), (1, 0), "{once}");
    }
    // Lives 1, 2 and 3 started at record 0.
    assert_eq!((result.lives_fresh, result.lives_resumed), (3, 6));
}

// @spec NC-GYM-CARD-PROOF-363
#[test]
fn a_life_that_replays_from_record_0_fails_the_run_although_its_digest_is_right() {
    let (result, _) = run(&[Commits(1)], Fault::Replays);
    assert!(failed(&result).contains(RESUME_POINT), "{:?}", result.assertions);
}

// A life that has finished when its kill comes is still a life after a kill, and its evidence is about to be removed.
// @spec NC-GYM-CARD-PROOF-361, NC-GYM-CARD-PROOF-363
#[test]
fn a_life_that_outran_its_kill_is_checked_before_the_directory_is_emptied() {
    let (result, script) = run(&[Commits(2), TooLate], Fault::Replays);
    assert_eq!((failed(&result), result.drawn, script.clears), (BTreeSet::from([RESUME_POINT]), 2, 0));
}

// The images are what the disk holds; that a commit was lost shows in the next life's evidence or here.
// @spec NC-GYM-CARD-PROOF-363
#[test]
fn a_directory_whose_images_exist_and_are_all_invalid_fails_the_run() {
    let (result, _) = run(&[Commits(1)], Fault::InvalidImages);
    assert!(result.failures.iter().any(|f| f.contains("a wrong root")), "{:?}", result.failures);
}

// @spec NC-GYM-CARD-PROOF-363
#[test]
fn a_life_that_resumes_above_record_0_where_no_image_was_left_fails_the_run() {
    let (result, _) = run(&[Commits(1)], Fault::LosesTheImages);
    assert!(failed(&result).contains(RESUME_POINT), "{:?}", result.assertions);
}

// @spec NC-GYM-CARD-PROOF-364
#[test]
fn a_surviving_header_that_differs_in_any_of_its_four_fields_fails_the_run() {
    for field in 0..4 {
        let (result, _) = run(&[Commits(1)], Fault::Header(field));
        assert!(failed(&result).contains(SURVIVOR_HEADER), "field {field}: {:?}", result.assertions);
    }
}

// @spec NC-GYM-CARD-PROOF-364
#[test]
fn a_survivor_that_the_reference_never_committed_fails_the_run() {
    let mut reference = reference();
    reference.epochs.epochs.remove(0);
    let result = drive(&case(), &reference, &mut Script::new(&[Commits(1)], Fault::None));
    assert!(failed(&result).contains(SURVIVOR_HEADER), "{:?}", result.assertions);
}

// @spec NC-GYM-CARD-PROOF-365
#[test]
fn a_life_whose_first_epoch_is_not_the_one_after_the_survivor_fails_the_run() {
    let (result, _) = run(&[Commits(2)], Fault::SkipsAnEpoch);
    assert_eq!(failed(&result), BTreeSet::from([NEXT_EPOCH]));
}

// @spec NC-GYM-CARD-PROOF-366
#[test]
fn a_run_whose_kills_all_landed_before_the_first_commit_fails() {
    let (result, _) = run(&[Commits(0), BeforeRestore], Fault::None);
    assert_eq!((result.landed, failed(&result)), (10, BTreeSet::from([PAST_FIRST_COMMIT])));
    assert_eq!(count(&result, SURVIVOR_HEADER), (0, 0), "no survivor, so nothing was compared");
}

// @spec NC-GYM-CARD-PROOF-367
#[test]
fn the_last_life_has_to_reach_the_end_with_the_digest_of_the_uninterrupted_run() {
    for fault in [Fault::NeverEnds, Fault::OtherDigest] {
        let (result, script) = run(&[Commits(1), BeforeRestore], fault);
        assert_eq!((failed(&result), script.finished), (BTreeSet::from([FINISHED]), 1), "{fault:?}");
    }
}

// Without this a last life that left no evidence would skip the check of its resume point.
// @spec NC-GYM-CARD-PROOF-363, NC-GYM-CARD-PROOF-367
#[test]
fn a_last_life_without_a_line_of_its_restore_fails_the_run() {
    let (result, _) = run(&[Commits(1), BeforeRestore], Fault::NoLifeLine);
    assert!(!result.failures.is_empty(), "{:?}", result.assertions);
}

// A later kill or a cleared directory would destroy what the failure left.
// @spec NC-GYM-CARD-PROOF-369
#[test]
fn a_run_ends_at_its_first_failed_check() {
    let (result, script) = run(&[Commits(1), TooLate], Fault::Header(0));
    assert_eq!((result.drawn, script.clears, script.finished), (1, 0, 0));
}

// ---- Several runs -------------------------------------------------------------------------------

// @spec NC-GYM-CARD-PROOF-369
#[test]
fn the_directory_of_a_failed_run_is_kept_and_that_of_a_passed_one_is_not() {
    let scratch = scratch("external-kept");
    let all = cases(Scale::Fast);
    let mut dirs = BTreeMap::new();
    let results = run_all(&all, &scratch, &mut |case, dir| {
        write(&dir.join("evidence"), "kept");
        dirs.insert(case.id(), dir.to_owned());
        let fault = if case.id() == "hostile-2" { Fault::OtherDigest } else { Fault::None };
        Ok(drive(case, &reference(), &mut Script::new(&[Commits(1), BeforeRestore], fault)))
    });
    assert_eq!(results.len(), 4, "a failed run does not end the suite");
    for (id, dir) in &dirs {
        assert!(dir.starts_with(&scratch));
        assert_eq!(dir.join("evidence").exists(), id == "hostile-2", "{id}");
    }
    let kept = dirs["hostile-2"].display().to_string();
    assert!(results[1].failures.iter().any(|f| f.contains(&kept)), "a failure names the kept directory: {:?}", results[1].failures);
}

// @spec NC-GYM-CARD-PROOF-369, NC-GYM-CARD-PROOF-415, NC-GYM-CARD-PROOF-741
#[test]
fn a_run_that_an_error_ended_is_a_failed_case_whose_directory_is_kept_and_the_other_runs_are_made() {
    let scratch = scratch("external-error");
    let mut made = Vec::new();
    let results = run_all(&cases(Scale::Fast), &scratch, &mut |case, dir| {
        write(&dir.join("evidence"), "kept");
        made.push(case.id());
        if case.id() == "hostile-2" {
            return Err(ProofError::new(74, "an image cannot be read"));
        }
        Ok(drive(case, &reference(), &mut Script::new(&[Commits(1), BeforeRestore], Fault::None)))
    });
    assert_eq!(made, ["hostile-1", "hostile-2", "dense-1", "dense-2"]);
    let kept = scratch.join("hostile-2");
    let of_error = results[1].failures.join("; ");
    for words in ["exit 74", "an image cannot be read", &kept.display().to_string()] {
        assert!(of_error.contains(words), "{words}: {of_error}");
    }
    for id in &made {
        assert_eq!(scratch.join(id).join("evidence").exists(), id == "hostile-2", "{id}");
    }
    let report = report(Scale::Fast, &results, true);
    assert!(!report.passed());
    assert_eq!((report.cases_passed, report.cases_failed), (3, 1), "{}", report.render());
    assert!(report.render().contains("an image cannot be read") && !report.render().contains("--case"), "{}", report.render());
}

// @spec NC-GYM-CARD-PROOF-821
#[test]
fn a_run_that_panics_is_a_failed_case_with_the_message_whose_directory_is_kept_and_the_other_runs_are_made() {
    let scratch = scratch("external-panic");
    let results = run_all(&cases(Scale::Fast), &scratch, &mut |case, dir| {
        write(&dir.join("evidence"), "kept");
        assert_ne!(case.id(), "hostile-2", "an offset out of range");
        Ok(drive(case, &reference(), &mut Script::new(&[Commits(1), BeforeRestore], Fault::None)))
    });
    let of_panic = results[1].failures.join("; ");
    assert!(of_panic.contains("panicked") && of_panic.contains("an offset out of range"), "{of_panic}");
    assert!(scratch.join("hostile-2/evidence").exists());
    let report = report(Scale::Fast, &results, true);
    assert!(!report.passed());
    assert_eq!((report.cases_passed, report.cases_failed), (3, 1), "{}", report.render());
}

// The kills that landed before the error are on record.
// @spec NC-GYM-CARD-PROOF-741
#[test]
fn a_run_whose_evidence_cannot_be_read_after_its_third_kill_fails_with_the_error_and_the_three_kills() {
    let mut script = Script::new(&[Commits(1)], Fault::Unreadable);
    let result = drive(&case(), &reference(), &mut script);
    assert_eq!((result.planned, result.landed, result.drawn, script.finished), (10, 3, 3, 0));
    assert!(result.failures.len() == 1 && result.failures[0].contains("exit 65") && result.failures[0].contains("line 7 is malformed"), "{:?}", result.failures);
}

// `false` makes no run, so there is nothing to compare the runs over either stream with.
// @spec NC-GYM-CARD-PROOF-415, NC-GYM-CARD-PROOF-741
#[test]
fn without_the_uninterrupted_run_of_a_stream_each_run_over_it_is_a_failed_case_and_the_suite_reports() {
    let report = external::external(&SuiteContext { binary: "/bin/false".into(), ..context("external-false", None) }).unwrap();
    assert!(!report.passed());
    assert_eq!((report.cases_passed, report.cases_failed), (0, 4), "{}", report.render());
    for case in cases(Scale::Fast) {
        let of_case: Vec<&String> = report.failures.iter().filter(|f| f.starts_with(&case.id())).collect();
        assert!(of_case.iter().any(|f| f.contains(&format!("the uninterrupted run over {} failed", case.stream))), "{of_case:?}");
    }
}

fn processes(name: &str, binary: &str) -> Processes {
    Processes { binary: binary.into(), dir: scratch(name) }
}

// @spec NC-GYM-CARD-PROOF-363
#[test]
fn two_damaged_images_on_disk_are_told_from_no_image() {
    let mut lives = processes("external-damaged", "/bin/false");
    assert_eq!(lives.on_disk().unwrap(), OnDisk::Nothing);
    write(&lives.dir.join(files::IMAGE_A), "no image");
    write(&lives.dir.join(files::IMAGE_B), "");
    let OnDisk::Invalid(why) = lives.on_disk().unwrap() else { panic!("{:?}", lives.on_disk()) };
    assert!(why.contains(files::IMAGE_A) && why.contains(files::IMAGE_B), "{why}");
}

// An earlier life left a digest, so only the exit code says that this one did not finish.
// @spec NC-GYM-CARD-PROOF-367
#[test]
fn a_last_life_that_exits_1_did_not_finish_whatever_digest_is_on_disk() {
    let digest = format!("digest {}\n", "ab".repeat(32));
    let mut lives = processes("external-exit-1", "/bin/false");
    write(&lives.dir.join("digest.txt"), &digest);
    let why = lives.finish().unwrap().unwrap_err();
    assert!(why.contains("exit status: 1"), "{why}");
    let mut lives = processes("external-exit-0", "/bin/true");
    write(&lives.dir.join("digest.txt"), &digest);
    assert_eq!(lives.finish().unwrap(), Ok("ab".repeat(32)));
}

/// Lives that notice when two of them, or two runs, overlap.
struct Alone<'a> {
    script: Script,
    alive: &'a Cell<u32>,
}

impl Alone<'_> {
    fn alone<T>(&mut self, act: impl FnOnce(&mut Script) -> T) -> T {
        assert_eq!(self.alive.replace(1), 0, "a second life was started");
        let result = act(&mut self.script);
        self.alive.set(0);
        result
    }
}

impl Lives for Alone<'_> {
    fn kill_after(&mut self, delay: Duration) -> Result<Ending, ProofError> {
        self.alone(|s| s.kill_after(delay))
    }
    fn on_disk(&mut self) -> Result<OnDisk, ProofError> {
        self.alone(|s| s.on_disk())
    }
    fn epochs(&mut self) -> Result<Epochs, ProofError> {
        self.alone(|s| s.epochs())
    }
    fn clear(&mut self) -> Result<(), ProofError> {
        self.alone(|s| s.clear())
    }
    fn finish(&mut self) -> Result<Result<String, String>, ProofError> {
        self.alone(|s| s.finish())
    }
}

// `run_all` takes a function that cannot be called twice at once, and a run holds its lives exclusively.
// @spec NC-GYM-CARD-PROOF-414
#[test]
fn the_runs_and_their_lives_follow_one_another_on_one_thread() {
    let caller = std::thread::current().id();
    let alive = Cell::new(0);
    let mut order = Vec::new();
    run_all(&cases(Scale::Long), &scratch("external-order"), &mut |case, _| {
        assert_eq!(std::thread::current().id(), caller);
        order.push(case.id());
        Ok(drive(case, &reference(), &mut Alone { script: Script::new(&[Commits(1), BeforeRestore], Fault::None), alive: &alive }))
    });
    assert_eq!(order, ["hostile-1", "hostile-2", "dense-1", "dense-2"]);
}

// ---- Real processes -----------------------------------------------------------------------------

/// Waits for something that happens in the end, on a machine of any speed.
fn until(happened: impl Fn() -> bool) {
    while !happened() {
        std::thread::sleep(Duration::from_millis(10));
    }
}

// The child starts a child of its own and notes its number.
// @spec NC-GYM-CARD-PROOF-360
#[test]
fn a_kill_from_outside_ends_the_whole_process_group_of_a_life_with_signal_9() {
    let dir = scratch("external-group");
    let mut life = Command::new("sh");
    life.arg("-c").arg("sleep 60 & echo $! > pid; wait").current_dir(&dir);
    // Killed once the number is written, however long the shell takes for it.
    let written = |_| until(|| std::fs::read_to_string(dir.join("pid")).is_ok_and(|pid| pid.ends_with('\n')));
    assert_eq!(kill_after(&mut life, &mut { written }).unwrap(), Ending::Killed);
    let pid = super::read(&dir.join("pid"));
    // It is gone, or dead and not yet collected by its new parent.
    let gone = || std::fs::read_to_string(format!("/proc/{}/stat", pid.trim())).map_or(true, |stat| stat.contains(") Z "));
    assert!((0..1_000).any(|_| gone() || {
        std::thread::sleep(Duration::from_millis(10));
        false
    }), "process {pid} of the group outlived the kill");
}

// @spec NC-GYM-CARD-PROOF-361
#[test]
fn a_life_that_ended_before_its_kill_is_told_from_one_that_was_killed() {
    // An ended child is not collected before the kill, so its state is there to read.
    let ended = |id: u32| until(|| std::fs::read_to_string(format!("/proc/{id}/stat")).unwrap().contains(") Z "));
    let end = |script: &str| kill_after(Command::new("sh").arg("-c").arg(script), &mut { ended }).unwrap();
    assert_eq!(end("exit 0"), Ending::Finished);
    let Ending::Failed(why) = end("echo lost >&2; exit 65") else { panic!("exit 65 is a failure") };
    assert!(why.contains("65") && why.contains("lost"), "{why}");
    // Dead of a signal, but not of the kill.
    assert!(matches!(end("kill -SEGV $$"), Ending::Failed(_)));
}

// @spec NC-GYM-CARD-PROOF-361
#[test]
fn clearing_a_run_directory_leaves_the_ingress_and_its_manifest_and_nothing_else() {
    let dir = scratch("external-clear");
    let gone = [files::IMAGE_A, files::IMAGE_B, "sp.a.tmp", files::EGRESS, files::DLQ, files::LOCK, "epochs.tsv", "command.lock", "export.bin", "digest.txt", "images/epoch-1.img"];
    for name in gone.iter().chain(&[files::INGRESS, files::MANIFEST]) {
        write(&dir.join(name), name);
    }
    clear_directory(&dir).unwrap();
    let left: BTreeSet<String> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    assert_eq!(left, BTreeSet::from([files::INGRESS.to_owned(), files::MANIFEST.to_owned()]));
    assert_eq!(super::read(&dir.join(files::INGRESS)), files::INGRESS);
}

// ---- The report ---------------------------------------------------------------------------------

fn context(name: &str, case: Option<&str>) -> SuiteContext {
    SuiteContext { scale: Scale::Fast, binary: PathBuf::from(env!("CARGO_BIN_EXE_card-year")), scratch: scratch(name), case: case.map(str::to_owned) }
}

fn right_runs() -> Vec<RunResult> {
    let steps = [Commits(1), BeforeRestore];
    cases(Scale::Fast).iter().map(|c| drive(c, &reference(), &mut Script::new(&steps, Fault::None))).collect()
}

// @spec NC-GYM-CARD-PROOF-368
#[test]
fn the_printed_result_says_not_replayable_whether_it_passed_or_failed() {
    let mut results = right_runs();
    let passed = report(Scale::Fast, &results, true);
    assert!(passed.passed() && passed.render().contains("not replayable"), "{}", passed.render());
    results[3] = run(&[Commits(1)], Fault::OtherDigest).0;
    let failed = report(Scale::Fast, &results, true);
    assert!(!failed.passed() && failed.render().contains("not replayable"), "{}", failed.render());
    // There is no command that repeats a case of this suite.
    assert!(!failed.render().contains("--case"), "{}", failed.render());
}

// Kills that came too late are drawn again, so they are told apart and are no planned kills that failed to land.
// @spec NC-GYM-CARD-PROOF-359, NC-GYM-CARD-PROOF-361
#[test]
fn the_report_counts_planned_and_landed_kills_and_names_the_draws_that_came_too_late() {
    let mut results = right_runs();
    results[0] = run(&[Commits(1), TooLate], Fault::None).0;
    let report = report(Scale::Fast, &results, true);
    let faults: Vec<(u64, u64)> = report.faults.values().map(|f| (f.planned, f.landed)).collect();
    assert_eq!((report.suite, faults, report.cases_passed), (Suite::External, vec![(40, 40)], 4));
    assert!(report.notes.iter().any(|n| n.contains("hostile-1") || n.contains("dense-1")), "{:?}", report.notes);
}

// Each assertion taken out of one run, or out of all, as if the check had been skipped.
// @spec NC-GYM-CARD-PROOF-362, NC-GYM-CARD-PROOF-363, NC-GYM-CARD-PROOF-364, NC-GYM-CARD-PROOF-365, NC-GYM-CARD-PROOF-366, NC-GYM-CARD-PROOF-367
#[test]
fn the_suite_fails_when_any_of_its_assertions_was_never_evaluated() {
    assert!(report(Scale::Fast, &right_runs(), true).passed());
    for once in [KILLS_LANDED, PAST_FIRST_COMMIT, FINISHED] {
        let mut results = right_runs();
        results[2].assertions.remove(once);
        assert!(!report(Scale::Fast, &results, true).passed(), "skipped in one run: {once}");
    }
    for (conditional, _) in CONDITIONAL {
        let mut results = right_runs();
        for result in &mut results {
            result.assertions.remove(conditional);
        }
        assert!(!report(Scale::Fast, &results, true).passed(), "never evaluated: {conditional}");
    }
    assert!(!report(Scale::Fast, &[], true).passed(), "no run at all");
}

// A failed check need not be a failed assertion, and with one case alone no floor would notice.
// @spec NC-GYM-CARD-PROOF-362, NC-GYM-CARD-PROOF-524
#[test]
fn a_failure_of_a_run_fails_the_suite_with_floors_and_without() {
    for floors in [true, false] {
        assert!(report(Scale::Fast, &right_runs(), floors).passed());
        let mut results = right_runs();
        results[1].failures.push("the last life left no line".into());
        let failed = report(Scale::Fast, &results, floors);
        assert!(!failed.passed() && failed.cases_failed == 1 && failed.render().contains("the last life left no line"), "{}", failed.render());
    }
}

// @spec NC-GYM-CARD-PROOF-363, NC-GYM-CARD-PROOF-364, NC-GYM-CARD-PROOF-365
#[test]
fn the_table_of_floors_has_a_row_for_each_conditional_assertion_of_the_suite() {
    let rows: BTreeMap<&str, [u64; 3]> = FLOORS.iter().filter(|f| f.suite == Suite::External).map(|f| (f.assertion, f.floors)).collect();
    assert_eq!(rows, BTreeMap::from(CONDITIONAL));
}

// @spec NC-GYM-CARD-PROOF-524
#[test]
fn one_case_alone_runs_alone_and_an_unknown_case_is_a_usage_error() {
    let report = external::external(&context("external-case", Some("dense-2"))).unwrap();
    assert_eq!((report.cases_passed, report.cases_failed), (1, 0), "{}", report.render());
    assert_eq!(external::external(&context("external-no-case", Some("dense-3"))).unwrap_err().exit, 64);
}

// @spec NC-GYM-CARD-PROOF-359, NC-GYM-CARD-PROOF-360, NC-GYM-CARD-PROOF-363, NC-GYM-CARD-PROOF-364, NC-GYM-CARD-PROOF-365, NC-GYM-CARD-PROOF-366, NC-GYM-CARD-PROOF-367
#[test]
#[ignore = "run by hand: the suite `external` is in no fast tier"]
fn the_suite_passes_over_real_processes() {
    let report = external::external(&context("external-suite", None)).unwrap();
    assert!(report.passed(), "{}", report.render());
    assert_eq!(report.cases_passed, 4);
}
