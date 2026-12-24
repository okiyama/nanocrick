// lane: proof-evidence
//! `attack external`: the rules of a run over lives that a table scripts, then real processes.

use super::{scratch, write};
use nc_gym_card::proof::epochs::{EpochLine, Epochs, EpochsWriter, LifeLine, Mark};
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
const IDS: [u64; 12] = [1, 2, 4, 7, 8, 9, 11, 12, 14, 15, 17, 18];
/// How many of them a stream like `dense` has.
const FEW: usize = 6;

fn line(mark: Mark, life: u64, nth: usize) -> EpochLine {
    let n = nth as u64 + 1;
    EpochLine { mark, life, epoch_id: IDS[nth], ingress: 100 * n, egress: 10 * n, dlq: n, state_root: [n as u8; 32], header: [0; 128] }
}

fn reference() -> Reference {
    reference_of(FEW)
}

/// The uninterrupted run over a stream with this many epochs.
fn reference_of(length: usize) -> Reference {
    let epochs = Epochs {
        lives: vec![LifeLine { life: 0, epoch_id: 0, ingress: 0 }],
        epochs: (0..length).map(|n| line(Mark::Closed, 0, n)).collect(),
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
    /// No life commits when the kill waits for a commit.
    NeverCommits,
    /// Every life dies before its restore ends when the kill waits for a commit.
    DiesWaiting,
    /// Every life has finished the stream when the kill that waits for a commit comes.
    FinishesWaiting,
    /// A life that finished before its kill has left no line of its restore.
    LateWithoutLifeLine,
    /// A restore cut short has emptied the older image file.
    EmptiesTheOlder,
    /// A restore cut short has removed the newest image.
    RemovesTheNewest,
}

struct Script {
    steps: Vec<Step>,
    next: usize,
    fault: Fault,
    /// Epochs of the stream.
    length: usize,
    /// Epochs on disk.
    committed: usize,
    /// The older image file is empty.
    emptied: bool,
    /// Waiting kills asked for.
    waits: usize,
    epochs: Epochs,
    delays: Vec<Duration>,
    clears: usize,
    finished: usize,
}

impl Script {
    /// Repeats its steps for as long as it is asked.
    fn new(steps: &[Step], fault: Fault) -> Script {
        Script { steps: steps.to_vec(), next: 0, fault, length: FEW, committed: 0, emptied: false, waits: 0, epochs: Epochs::default(), delays: vec![], clears: 0, finished: 0 }
    }
    /// The lives over a stream with this many epochs.
    fn over(self, length: usize) -> Script {
        Script { length, ..self }
    }
    fn life(&mut self, commits: usize) {
        let life = self.epochs.lives.len() as u64;
        let from = if self.fault == Fault::Replays { 0 } else { self.committed };
        let (epoch_id, ingress) = if from == 0 { (0, 0) } else { (IDS[from - 1], 100 * from as u64) };
        self.epochs.lives.push(LifeLine { life, epoch_id, ingress });
        let to = (from + commits).min(self.length);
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
            BeforeRestore => {
                self.emptied |= self.fault == Fault::EmptiesTheOlder;
                if self.fault == Fault::RemovesTheNewest {
                    self.committed = self.committed.saturating_sub(1);
                }
                Ending::Killed
            }
            Commits(n) => {
                self.life(n);
                Ending::Killed
            }
            TooLate if self.fault == Fault::LateWithoutLifeLine => Ending::Finished,
            TooLate => {
                self.life(self.length);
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
    fn kill_after_first_commit(&mut self) -> Result<Ending, ProofError> {
        self.waits += 1;
        if self.fault == Fault::NeverCommits {
            self.life(0);
            return Ok(Ending::Killed);
        }
        if self.fault == Fault::DiesWaiting {
            return Ok(Ending::Killed);
        }
        if self.fault == Fault::FinishesWaiting {
            self.life(self.length);
            return Ok(Ending::Finished);
        }
        // A life from the last epoch has nothing left to commit.
        let ending = if self.committed == self.length { Ending::Finished } else { Ending::Killed };
        self.life(1);
        Ok(ending)
    }
    /// The epoch `n` is in the file `n % 2`.
    fn image_files(&mut self) -> Result<[Option<Vec<u8>>; 2], ProofError> {
        let mut found = [None, None];
        for n in self.committed.saturating_sub(1).max(1)..=self.committed {
            found[n % 2] = Some(if self.emptied && n < self.committed { vec![] } else { vec![n as u8; 8] });
        }
        Ok(found)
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
            self.life(self.length);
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

/// The runs of the suite, in order.
const ALL: [&str; 15] = [
    "hostile-1", "hostile-2", "dense-1", "dense-2", "payments-1", "payments-2", "hostile-payments-1", "hostile-payments-2", "calendar-1", "calendar-2",
    "hostile-restore", "dense-restore", "payments-restore", "hostile-payments-restore", "calendar-restore",
];

// @spec NC-GYM-CARD-PROOF-359, NC-GYM-CARD-PROOF-915
#[test]
fn every_scale_makes_two_runs_of_ten_kills_and_one_that_cuts_a_restore_over_each_of_five_streams() {
    for scale in SCALES {
        let all = cases(scale);
        assert_eq!(all.iter().map(ExternalCase::id).collect::<Vec<_>>(), ALL);
        assert_eq!(all.iter().map(|c| c.seed).collect::<BTreeSet<_>>().len(), 15, "a run that repeats another's delays adds nothing");
        assert!(all.iter().all(|c| (c.run == RESTORE_RUN) == c.id().ends_with("-restore")));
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
    let (result, _) = run(&[Commits(0), BeforeRestore], Fault::NeverCommits);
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

// ---- The run that cuts a restore short ----------------------------------------------------------

fn restore_run(steps: &[Step], fault: Fault) -> (RunResult, Script) {
    let mut script = Script::new(steps, fault);
    let result = drive(&ExternalCase { stream: "payments", run: RESTORE_RUN, seed: 7 }, &reference(), &mut script);
    (result, script)
}

// A kill before the restore ends counts only when there was an image to restore.
// @spec NC-GYM-CARD-PROOF-367, NC-GYM-CARD-PROOF-915, NC-GYM-CARD-PROOF-917
#[test]
fn a_restore_run_goes_on_until_a_kill_ends_a_life_with_an_image_before_its_restore_does_and_then_finishes() {
    let steps = [BeforeRestore, Commits(0), Commits(1), Commits(2), TooLate, BeforeRestore, Commits(1), Commits(0), BeforeRestore, Fails];
    let (result, script) = restore_run(&steps, Fault::None);
    assert_eq!(result.failures, Vec::<String>::new());
    assert_eq!((result.drawn, script.next, script.clears, script.finished, script.waits), (9, 9, 1, 1, 0));
    for once in [CUT_RESTORE, IMAGES_KEPT, FINISHED] {
        assert_eq!(count(&result, once), (1, 0), "{once}");
    }
    for of_planned in [KILLS_LANDED, PAST_FIRST_COMMIT, OFTEN_ENOUGH] {
        assert_eq!(count(&result, of_planned), (0, 0), "{of_planned}");
    }
    assert_eq!(result.planned, 0, "none of its kills is a planned one");
}

// @spec NC-GYM-CARD-PROOF-1131
#[test]
fn each_draw_against_a_life_with_an_image_halves_the_bound_of_the_next_one_and_other_draws_have_the_whole_bound() {
    let steps = [Commits(0), Commits(1), Commits(0), Commits(1), TooLate, Commits(0), Commits(1), Commits(0), BeforeRestore];
    let (_, script) = restore_run(&steps, Fault::None);
    let halvings = [0, 0, 0, 1, 2, 0, 0, 3, 4];
    let wall = reference().wall;
    let wanted: Vec<Duration> = halvings.iter().enumerate().map(|(n, h)| Delays::new(7, wall / (1 << h)).nth(n).unwrap()).collect();
    assert_eq!(script.delays, wanted);
}

// @spec NC-GYM-CARD-PROOF-916, NC-GYM-CARD-PROOF-1134
#[test]
fn lives_that_no_kill_ends_before_their_restore_is_complete_fail_the_restore_run_by_name_after_100_draws() {
    for steps in [[Commits(1), Commits(0)], [TooLate, BeforeRestore]] {
        let (result, script) = restore_run(&steps, Fault::None);
        assert_eq!((result.drawn, failed(&result), script.finished), (100, BTreeSet::from([CUT_RESTORE]), 0));
        assert!(result.failures.iter().any(|f| f.contains("payments-restore") && f.contains(CUT_RESTORE)), "{:?}", result.failures);
    }
    // The hundredth draw may still be the one.
    let mut steps = vec![Commits(0); 98];
    steps.insert(0, Commits(1));
    steps.push(BeforeRestore);
    let (result, _) = restore_run(&steps, Fault::None);
    assert_eq!((result.drawn, result.failures), (100, vec![]));
}

// Every other check passes in both: the survivor is a sound image, and the digest is right.
// @spec NC-GYM-CARD-PROOF-917, NC-GYM-CARD-PROOF-1134
#[test]
fn a_cut_restore_that_changed_either_image_file_fails_the_restore_run_by_name() {
    for fault in [Fault::EmptiesTheOlder, Fault::RemovesTheNewest] {
        let (result, _) = restore_run(&[Commits(3), BeforeRestore], fault);
        assert_eq!(failed(&result), BTreeSet::from([IMAGES_KEPT]), "{fault:?}: {:?}", result.failures);
        assert!(result.failures.iter().any(|f| f.contains(IMAGES_KEPT)), "{:?}", result.failures);
    }
}

// ---- Nothing is skipped, and enough happened ----------------------------------------------------

// @spec NC-GYM-CARD-PROOF-918, NC-GYM-CARD-PROOF-1125, NC-GYM-CARD-PROOF-1126
#[test]
fn a_run_notes_how_often_each_check_was_due_from_what_its_lives_did() {
    let steps = [Commits(0), Commits(0), Commits(1), BeforeRestore, Commits(1), Commits(0), Commits(1), Commits(0), Commits(1), BeforeRestore];
    let (result, _) = run(&steps, Fault::None);
    // Ten kills landed and two of the lives after one died before their restore ended.
    assert_eq!(result.due, BTreeMap::from([(RESUME_POINT, 8), (SURVIVOR_HEADER, 8), (NEXT_EPOCH, 5)]));
    assert_eq!(result.skipped(), Vec::<String>::new());
}

// With `--case` no floor applies, and the run fails all the same.
// @spec NC-GYM-CARD-PROOF-918, NC-GYM-CARD-PROOF-1125, NC-GYM-CARD-PROOF-1126, NC-GYM-CARD-PROOF-1134
#[test]
fn a_run_with_one_check_fewer_than_what_happened_calls_for_fails_by_name_alone_too() {
    for index in [0, 2, 4, 10] {
        for (check, _) in CONDITIONAL {
            let mut result = right_runs().remove(index);
            let evaluated = &mut result.assertions.entry(check).or_default().evaluated;
            assert!(*evaluated > 0, "{}: {check} never held", result.id);
            *evaluated -= 1;
            let skipped = result.skipped();
            assert!(skipped.len() == 1 && skipped[0].contains(check) && skipped[0].contains("skipped"), "{skipped:?}");
            let report = report(Scale::Fast, &[result], false);
            assert!(!report.passed() && report.cases_failed == 1, "{}", report.render());
            assert!(report.failures.iter().any(|f| f.contains(check) && f.contains("skipped")), "{:?}", report.failures);
        }
    }
}

// The life had finished, so it was past its restore, and nothing said where it had resumed.
// @spec NC-GYM-CARD-PROOF-918
#[test]
fn a_life_that_finished_without_a_line_of_its_restore_fails_the_run_as_a_skipped_check() {
    let (result, _) = run(&[Commits(2), TooLate], Fault::LateWithoutLifeLine);
    assert!(result.failures.iter().any(|f| f.contains(RESUME_POINT) && f.contains("skipped")), "{:?}", result.failures);
}

/// A run with ten planned kills over a stream of twelve epochs.
fn long_run(steps: &[Step], fault: Fault) -> (RunResult, Script) {
    let mut script = Script::new(steps, fault).over(IDS.len());
    let result = drive(&ExternalCase { stream: "payments", run: 1, seed: 7 }, &reference_of(IDS.len()), &mut script);
    (result, script)
}

// Ten early kills, as on a fast machine: no image, no first epoch. The waiting kills bring what is missing and no more.
// @spec NC-GYM-CARD-PROOF-366, NC-GYM-CARD-PROOF-1129
#[test]
fn a_run_whose_planned_kills_all_came_early_reaches_its_numbers_with_waiting_kills() {
    let (result, script) = long_run(&[Commits(0)], Fault::None);
    assert_eq!(result.failures, Vec::<String>::new());
    // Five waiting kills leave the five images; each of their lives gives a first epoch.
    assert_eq!((result.landed, result.waited, result.drawn, script.waits), (10, 5, 15, 5));
    assert_eq!(count(&result, SURVIVOR_HEADER), (5, 0));
    assert_eq!(count(&result, OFTEN_ENOUGH), (1, 0));
    // One that already has its numbers makes no waiting kill.
    let (_, script) = long_run(&[Commits(1)], Fault::None);
    assert_eq!(script.waits, 0);
}

// Late kills: the images are there and no life after a kill commits. Only the first epochs are missing.
// @spec NC-GYM-CARD-PROOF-1129
#[test]
fn first_epochs_are_waited_for_over_a_stream_of_more_than_ten_epochs_and_not_over_one_of_fewer() {
    let mut steps = vec![Commits(1)];
    steps.extend([Commits(0); 9]);
    let (result, script) = long_run(&steps, Fault::None);
    assert_eq!((result.failures.len(), script.waits), (0, 3));
    let (result, script) = run(&steps, Fault::None);
    assert_eq!((result.failures.len(), script.waits), (0, 0));
}

// A life from the last epoch commits nothing: the directory is emptied and the run goes on from the start.
// @spec NC-GYM-CARD-PROOF-361, NC-GYM-CARD-PROOF-1129
#[test]
fn a_waiting_kill_that_finds_the_life_finished_empties_the_directory_and_the_run_goes_on() {
    let mut steps = vec![Commits(12)];
    steps.extend([Commits(0); 9]);
    let (result, script) = long_run(&steps, Fault::None);
    assert_eq!(result.failures, Vec::<String>::new());
    // The first finds a finished life. The next life starts afresh and follows no kill, so three more are needed.
    assert_eq!((script.clears, script.waits, result.waited), (1, 5, 4));
}

// @spec NC-GYM-CARD-PROOF-1130, NC-GYM-CARD-PROOF-1134
#[test]
fn lives_of_which_none_commits_after_a_kill_fail_the_run_by_name_after_100_draws() {
    let mut steps = vec![Commits(1)];
    steps.extend([Commits(0); 9]);
    let (result, script) = long_run(&steps, Fault::NeverCommits);
    assert_eq!((result.drawn, script.waits, script.finished), (100, 90, 0));
    assert_eq!(failed(&result), BTreeSet::from([OFTEN_ENOUGH]));
    assert!(result.failures.iter().any(|f| f.contains("payments-1") && f.contains(OFTEN_ENOUGH) && f.contains(NEXT_EPOCH)), "{:?}", result.failures);
}

// Over a stream of few epochs no first epoch is asked for, so resume points alone can be short.
// @spec NC-GYM-CARD-PROOF-1129, NC-GYM-CARD-PROOF-1130, NC-GYM-CARD-PROOF-1134
#[test]
fn a_run_over_few_epochs_that_is_short_of_resume_points_alone_waits_for_them_and_fails_by_name_without_them() {
    let mut steps = vec![Commits(1)];
    steps.extend([BeforeRestore; 9]);
    let (result, script) = run(&steps, Fault::None);
    assert_eq!(result.failures, Vec::<String>::new());
    // The three and the finishing life.
    assert_eq!((script.waits, count(&result, RESUME_POINT)), (3, (4, 0)));

    let (result, script) = run(&steps, Fault::DiesWaiting);
    assert_eq!((result.drawn, script.waits, script.finished), (100, 90, 0));
    assert_eq!(failed(&result), BTreeSet::from([OFTEN_ENOUGH]));
    assert!(result.failures.iter().any(|f| f.contains("dense-1") && f.contains(RESUME_POINT)), "{:?}", result.failures);
}

/// The runs with planned kills that count towards a check of a rules version, by index.
fn counting(results: &[RunResult], check: &str, version: u32) -> Vec<usize> {
    let all = cases(Scale::Fast);
    let counts = |c: &ExternalCase| c.run != RESTORE_RUN && rules_version(c.stream) == version && (check != NEXT_EPOCH || c.stream != "dense");
    (0..results.len()).filter(|i| counts(&all[*i])).collect()
}

/// Sets how often the runs with these indices evaluated a check, and how often it was due, to `total` altogether.
fn set_total(results: &mut [RunResult], check: &'static str, indices: &[usize], total: u64) {
    for (n, i) in indices.iter().enumerate() {
        let evaluated = if n == 0 { total } else { 0 };
        results[*i].assertions.entry(check).or_default().evaluated = evaluated;
        results[*i].due.insert(check, evaluated);
    }
}

/// Check, rules version and floor (`proof-design.md` §5.7).
const VERSION_FLOORS: [(&str, u32, u64); 6] =
    [(RESUME_POINT, 1, 12), (RESUME_POINT, 2, 18), (SURVIVOR_HEADER, 1, 20), (SURVIVOR_HEADER, 2, 30), (NEXT_EPOCH, 1, 6), (NEXT_EPOCH, 2, 18)];

// @spec NC-GYM-CARD-PROOF-919, NC-GYM-CARD-PROOF-1127, NC-GYM-CARD-PROOF-1128, NC-GYM-CARD-PROOF-1134
#[test]
fn one_check_below_the_floor_of_a_rules_version_fails_the_suite_however_many_the_other_runs_made() {
    assert_eq!(STREAMS.iter().map(|stream| rules_version(stream)).collect::<Vec<_>>(), [1, 1, 2, 2, 2]);
    for (check, version, floor) in VERSION_FLOORS {
        let judged = |total: u64, elsewhere: &dyn Fn(&ExternalCase) -> bool| {
            let mut results = right_runs();
            let own = counting(&results, check, version);
            // Many more in the runs that must not stand in.
            for (i, case) in cases(Scale::Fast).iter().enumerate() {
                if !own.contains(&i) && elsewhere(case) {
                    set_total(&mut results, check, &[i], 1_000);
                }
            }
            set_total(&mut results, check, &own, total);
            report(Scale::Fast, &results, true)
        };
        let reached = judged(floor, &|_| true);
        assert!(reached.passed(), "{}", reached.render());
        let name = of_version(check, version);
        let other_version = |c: &ExternalCase| c.run != RESTORE_RUN && rules_version(c.stream) != version;
        let restores = |c: &ExternalCase| c.run == RESTORE_RUN;
        let dense = |c: &ExternalCase| c.stream == "dense";
        for elsewhere in [&other_version as &dyn Fn(&ExternalCase) -> bool, &restores, &dense, &|_| true] {
            let below = judged(floor - 1, elsewhere);
            assert!(!below.passed(), "{name}: {}", below.render());
            assert!(below.render().contains(&name), "{}", below.render());
            let count = &below.assertions[&name];
            assert_eq!((count.evaluated, count.floor), (floor - 1, floor), "{name}");
        }
    }
}

// The waiting life goes on from the last epoch, gives the third resume point and finishes. The directory is emptied, and
// a finishing life there would follow no kill.
// @spec NC-GYM-CARD-PROOF-367, NC-GYM-CARD-PROOF-918, NC-GYM-CARD-PROOF-1126, NC-GYM-CARD-PROOF-1129, NC-GYM-CARD-PROOF-1130
#[test]
fn a_run_whose_last_number_came_from_a_life_that_finished_goes_on_until_a_kill_lands_and_then_finishes() {
    let mut steps = vec![Commits(6), Commits(0), Commits(0)];
    steps.extend([BeforeRestore; 7]);
    let (result, script) = run(&steps, Fault::None);
    assert_eq!(result.failures, Vec::<String>::new());
    assert_eq!((script.waits, script.clears, result.waited, script.finished), (2, 1, 1, 1));
    assert_eq!((count(&result, RESUME_POINT), count(&result, NEXT_EPOCH)), ((4, 0), (1, 0)), "the finishing life resumed");

    let (result, script) = run(&steps, Fault::FinishesWaiting);
    assert_eq!((result.drawn, script.waits, script.finished), (100, 90, 0));
    assert_eq!(failed(&result), BTreeSet::from([OFTEN_ENOUGH]));
    assert!(result.failures.iter().any(|f| f.contains("dense-1") && f.contains("no kill landed after")), "{:?}", result.failures);
}

// The same runs are made at every scale, so the numbers are the same.
// @spec NC-GYM-CARD-PROOF-919, NC-GYM-CARD-PROOF-1127, NC-GYM-CARD-PROOF-1128
#[test]
fn the_table_of_floors_holds_the_sums_over_both_rules_versions_at_every_scale() {
    let sum = |check| VERSION_FLOORS.iter().filter(|f| f.0 == check).map(|f| f.2).sum::<u64>();
    let rows: BTreeMap<&str, [u64; 3]> = CONDITIONAL.into();
    assert_eq!(rows, [RESUME_POINT, SURVIVOR_HEADER, NEXT_EPOCH].map(|check| (check, [sum(check); 3])).into());
}

// @spec NC-GYM-CARD-PROOF-915, NC-GYM-CARD-PROOF-917, NC-GYM-CARD-PROOF-1129
#[test]
fn the_suite_fails_when_a_run_left_out_a_check_that_every_run_of_its_kind_makes() {
    for (index, once) in [(0, OFTEN_ENOUGH), (9, OFTEN_ENOUGH), (10, CUT_RESTORE), (14, IMAGES_KEPT), (12, FINISHED)] {
        let mut results = right_runs();
        assert!(results[index].assertions.remove(once).is_some(), "{}: {once}", results[index].id);
        assert!(!report(Scale::Fast, &results, true).passed(), "{once}");
    }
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
    assert_eq!(results.len(), 15, "a failed run does not end the suite");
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
    assert_eq!(made, ALL);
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
    assert_eq!((report.cases_passed, report.cases_failed), (14, 1), "{}", report.render());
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
    assert_eq!((report.cases_passed, report.cases_failed), (14, 1), "{}", report.render());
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
    assert_eq!((report.cases_passed, report.cases_failed), (0, 15), "{}", report.render());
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
    fn kill_after_first_commit(&mut self) -> Result<Ending, ProofError> {
        self.alone(|s| s.kill_after_first_commit())
    }
    fn image_files(&mut self) -> Result<[Option<Vec<u8>>; 2], ProofError> {
        self.alone(|s| s.image_files())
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
    assert_eq!(order, ALL);
}

// ---- Real processes -----------------------------------------------------------------------------

// The child starts a child of its own and notes its number.
// @spec NC-GYM-CARD-PROOF-360
#[test]
fn a_kill_from_outside_ends_the_whole_process_group_of_a_life_with_signal_9() {
    let dir = scratch("external-group");
    let mut life = Command::new("sh");
    life.arg("-c").arg("sleep 60 & echo $! > pid; wait").current_dir(&dir);
    assert_eq!(kill_life(&mut life, Duration::from_secs(3)).unwrap(), Ending::Killed);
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
    let end = |script: &str| kill_life(Command::new("sh").arg("-c").arg(script), Duration::from_secs(3)).unwrap();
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

/// `card-year` replaced by a script that finds its run directory in `$dir`.
fn scripted_life(name: &str, script: &str) -> Processes {
    let root = scratch(name);
    super::executable(&root.join("life"), &format!("dir=$3\n{script}"));
    let dir = root.join("run");
    std::fs::create_dir_all(&dir).unwrap();
    Processes { binary: root.join("life"), dir }
}

// An older life's commit is there from the start, and so is this life's restore; neither is what the kill waits for.
// @spec NC-GYM-CARD-PROOF-1129
#[test]
fn a_waiting_kill_comes_after_the_first_commit_of_its_own_life_and_tells_how_a_life_ended_that_made_none() {
    let old = [line(Mark::Closed, 1, 0), line(Mark::Restored, 2, 1)];
    let text = |line: &EpochLine| {
        let dir = scratch("external-epoch-line");
        EpochsWriter::open(&dir).unwrap().epoch(line).unwrap();
        super::read(&dir.join("epochs.tsv")).lines().nth(1).unwrap().to_owned()
    };
    let script = format!("printf 'life\\t2\\t2\\t200\\n' >> $dir/epochs.tsv\nprintf '%s\\n' '{}' >> $dir/epochs.tsv\nsleep 1\nprintf '%s\\n' '{}' >> $dir/epochs.tsv\nsleep 60\n", text(&old[1]), text(&line(Mark::Closed, 2, 2)));
    let mut lives = scripted_life("external-wait", &script);
    let mut writer = EpochsWriter::open(&lives.dir).unwrap();
    writer.life(&LifeLine { life: 1, epoch_id: 0, ingress: 0 }).unwrap();
    writer.epoch(&old[0]).unwrap();
    assert_eq!(lives.kill_after_first_commit().unwrap(), Ending::Killed);
    assert_eq!(lives.epochs().unwrap().epochs.len(), 3, "the kill came before the commit or did not come");

    assert_eq!(scripted_life("external-wait-0", "exit 0\n").kill_after_first_commit().unwrap(), Ending::Finished);
    let Ending::Failed(why) = scripted_life("external-wait-65", "echo lost >&2\nexit 65\n").kill_after_first_commit().unwrap() else { panic!("exit 65 is a failure") };
    assert!(why.contains("65") && why.contains("lost"), "{why}");
}

// @spec NC-GYM-CARD-PROOF-917
#[test]
fn the_image_files_are_read_as_they_are_valid_or_not_and_a_missing_one_is_told_from_an_empty_one() {
    let mut lives = processes("external-image-files", "/bin/false");
    assert_eq!(lives.image_files().unwrap(), [None, None]);
    write(&lives.dir.join(files::IMAGE_A), "no image");
    assert_eq!(lives.image_files().unwrap(), [Some(b"no image".to_vec()), None]);
    write(&lives.dir.join(files::IMAGE_B), "");
    assert_eq!(lives.image_files().unwrap(), [Some(b"no image".to_vec()), Some(vec![])]);
}

// ---- The report ---------------------------------------------------------------------------------

fn context(name: &str, case: Option<&str>) -> SuiteContext {
    SuiteContext { scale: Scale::Fast, binary: PathBuf::from(env!("CARGO_BIN_EXE_card-year")), scratch: scratch(name), case: case.map(str::to_owned) }
}

fn right_runs() -> Vec<RunResult> {
    let steps = [Commits(1), BeforeRestore];
    let length = |c: &ExternalCase| if c.stream == "dense" { FEW } else { IDS.len() };
    cases(Scale::Fast).iter().map(|c| drive(c, &reference_of(length(c)), &mut Script::new(&steps, Fault::None).over(length(c)))).collect()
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
    assert_eq!((report.suite, faults, report.cases_passed), (Suite::External, vec![(100, 100)], 15));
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

// `calendar` has no fixture, so the suite writes its stream itself.
// @spec NC-GYM-CARD-PROOF-359, NC-GYM-CARD-PROOF-915, NC-GYM-CARD-PROOF-917, NC-GYM-CARD-PROOF-1129
#[test]
fn a_planned_run_and_a_restore_run_over_streams_with_payments_pass_over_real_processes() {
    for id in ["calendar-1", "payments-restore"] {
        let report = external::external(&context(&format!("external-{id}"), Some(id))).unwrap();
        assert!(report.passed() && report.cases_passed == 1, "{}", report.render());
        let once = if id == "calendar-1" { OFTEN_ENOUGH } else { IMAGES_KEPT };
        assert_eq!(report.assertions[once].evaluated, 1, "{}", report.render());
    }
}

// @spec NC-GYM-CARD-PROOF-359, NC-GYM-CARD-PROOF-360, NC-GYM-CARD-PROOF-363, NC-GYM-CARD-PROOF-364, NC-GYM-CARD-PROOF-365, NC-GYM-CARD-PROOF-366, NC-GYM-CARD-PROOF-367
#[test]
#[ignore = "run by hand: the suite `external` is in no fast tier"]
fn the_suite_passes_over_real_processes() {
    let report = external::external(&context("external-suite", None)).unwrap();
    assert!(report.passed(), "{}", report.render());
    assert_eq!(report.cases_passed, 15);
}
