// lane: proof-sim
//! The lost-write model and `attack power` (`proof-design.md` §6.4).

use super::{check, context, failures, good, in_turn, made_checks, short, short_reference};
use nanocrick::savepoint::{OpenMode, Storage};
use nanocrick::{NcError, Sink, WireRecord};
use nc_abi::bytemuck::{self, Zeroable};
use nc_abi::status;
use nc_dst::scenario::HANG_LIMIT;
use nc_dst::world::{Method, Mode};
use nc_gym_card::proof::power::model::{Call, Keep, Loss, LostFile, LostStorage, LostWrites, Syncs, PAGE};
use nc_gym_card::proof::power::{
    allowed_survivors, begin, call_gaps, control_gaps, first_commit_gap, judge_survivor, kept_as_planned, planned_cuts, power, power_cases, run_case, run_gaps, suite_failures, sweep, uncut, without_first_checkpoint, PowerCase, PowerOutcome,
    Uncut, Variant, CONDITIONAL, LOSSES, SHORT_OR_RIGHT, STREAMS, SURVIVOR,
};
use nc_gym_card::proof::fixtures::Stream;
use nc_gym_card::proof::sim::cases::middle;
use nc_gym_card::proof::sim::judge::{Observed, FINISHES, INVARIANTS, NO_HANG, OUTPUTS};
use nc_gym_card::proof::sim::runner::{Ending, SweepStream, PARTITIONS};
use nc_gym_card::proof::sim::tally::{landed_gaps, plan_gaps, CaseResult, Plan};
use nc_gym_card::proof::{Scale, SuiteReport};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const SCALES: [Scale; 3] = [Scale::Fast, Scale::Release, Scale::Long];
const SEEDS: u64 = 400;
const EGRESS: &str = "/sim/egress.bin";
const DLQ: &str = "/sim/dlq.bin";

fn path(name: &str) -> PathBuf {
    Path::new("/sim").join(name)
}

/// A model with one file `x` of durable content and a durable name, open for writing.
fn with_file(content: &[u8]) -> (LostWrites, LostStorage, LostFile) {
    let files = LostWrites::new(Syncs::Honest);
    let mut storage = files.storage();
    let mut file = storage.open(&path("x"), OpenMode::CreateTruncate).unwrap();
    storage.write_at(&mut file, 0, content).unwrap();
    storage.sync_data(&mut file).unwrap();
    storage.sync_dir(Path::new("/sim")).unwrap();
    (files, storage, file)
}

fn after(files: &LostWrites, keep: Keep, name: &str) -> Option<Vec<u8>> {
    files.after_cut(keep).read(&path(name))
}

/// What the seeded cuts leave of the file `x`.
fn seeded(files: &LostWrites) -> BTreeSet<Option<Vec<u8>>> {
    (0..SEEDS).map(|seed| after(files, Keep::Seeded(seed), "x")).collect()
}

/// The sets of names the seeded cuts leave.
fn seeded_names(files: &LostWrites) -> BTreeSet<Vec<PathBuf>> {
    (0..SEEDS).map(|seed| files.after_cut(Keep::Seeded(seed)).names()).collect()
}

fn names(list: &[&str]) -> Vec<PathBuf> {
    list.iter().map(|n| path(n)).collect()
}

const KEEPS: [Keep; 5] = [Keep::Nothing, Keep::Everything, Keep::Seeded(1), Keep::Seeded(2), Keep::Seeded(3)];

// ---- The model --------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-PROOF-344
#[test]
fn what_a_completed_sync_of_the_file_or_of_the_sink_covered_survives_every_cut() {
    let (files, mut storage, mut file) = with_file(&[1; 5000]);
    storage.set_len(&mut file, 3000).unwrap();
    storage.write_at(&mut file, 10, &[2; 20]).unwrap();
    storage.sync_data(&mut file).unwrap();
    let mut sink = files.sink(Path::new(EGRESS));
    sink.push(&[WireRecord::zeroed(); 40]).unwrap();
    assert_eq!(sink.sync().unwrap(), 40);
    storage.sync_dir(Path::new("/sim")).unwrap();
    let mut expected = vec![1; 3000];
    expected[10..30].fill(2);
    for keep in KEEPS {
        let left = files.after_cut(keep);
        assert_eq!(left.read(&path("x")).as_ref(), Some(&expected), "{keep:?}");
        assert_eq!(left.read(Path::new(EGRESS)), Some(vec![0; 40 * 128]), "{keep:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-344
#[test]
fn the_sync_of_one_file_covers_no_effect_on_another() {
    let (files, mut storage, _) = with_file(&[1; 10]);
    let mut other = storage.open(&path("y"), OpenMode::CreateTruncate).unwrap();
    storage.sync_dir(Path::new("/sim")).unwrap();
    let mut x = storage.open(&path("x"), OpenMode::ReadWrite).unwrap();
    storage.write_at(&mut x, 0, &[9; 10]).unwrap();
    storage.write_at(&mut other, 0, &[8; 10]).unwrap();
    storage.sync_data(&mut other).unwrap();
    assert_eq!(after(&files, Keep::Nothing, "x"), Some(vec![1; 10]));
    assert_eq!(after(&files, Keep::Nothing, "y"), Some(vec![8; 10]));
}

// @spec NC-GYM-CARD-PROOF-345
#[test]
fn each_page_piece_of_an_unsynced_write_is_kept_or_lost_whole_and_on_its_own() {
    // Bytes 4000 to 12999: four pieces, the first and the last shorter than a page.
    let (files, mut storage, mut file) = with_file(&[0; 4 * PAGE as usize]);
    storage.write_at(&mut file, 4000, &[7; 9000]).unwrap();
    let pieces = [4000..4096, 4096..8192, 8192..12288, 12288..13000];
    let mut expected = BTreeSet::new();
    for kept in 0u32..16 {
        let mut bytes = vec![0; 4 * PAGE as usize];
        for (n, piece) in pieces.iter().enumerate() {
            if kept >> n & 1 == 1 {
                bytes[piece.clone()].fill(7);
            }
        }
        expected.insert(Some(bytes));
    }
    assert!(seeded(&files) == expected, "the 16 subsets of four pieces, and nothing else");
}

// @spec NC-GYM-CARD-PROOF-345
#[test]
fn an_unsynced_length_change_is_kept_or_lost_apart_from_the_write_after_it() {
    let (files, mut storage, mut file) = with_file(&[1; 100]);
    storage.set_len(&mut file, 40).unwrap();
    storage.write_at(&mut file, 0, &[2; 10]).unwrap();
    let state = |len: usize, written: bool| {
        let mut bytes = vec![1; len];
        if written {
            bytes[..10].fill(2);
        }
        Some(bytes)
    };
    assert_eq!(seeded(&files), BTreeSet::from([state(100, false), state(100, true), state(40, false), state(40, true)]));
}

// @spec NC-GYM-CARD-PROOF-345
#[test]
fn an_unsynced_push_and_truncate_of_a_sink_are_effects_like_any_other() {
    let files = LostWrites::new(Syncs::Honest);
    let mut sink = files.sink(&path("x"));
    let ones: WireRecord = bytemuck::pod_read_unaligned(&[1; 128]);
    sink.push(&[ones; 2]).unwrap();
    sink.sync().unwrap();
    files.storage().sync_dir(Path::new("/sim")).unwrap();
    sink.truncate(1).unwrap();
    assert_eq!(sink.len_records().unwrap(), 1);
    sink.push(&[ones; 3]).unwrap();
    assert_eq!(sink.len_records().unwrap(), 4);
    // The push begins at byte 128 in every case: neither, the cut alone, the push alone or after the cut.
    assert_eq!(seeded(&files), BTreeSet::from([1, 2, 4].map(|n| Some(vec![1; n * 128]))));
    assert_eq!(after(&files, Keep::Nothing, "x"), Some(vec![1; 256]));
}

// @spec NC-GYM-CARD-PROOF-509
#[test]
fn kept_effects_are_applied_in_the_order_in_which_they_were_issued() {
    let (files, mut storage, mut file) = with_file(&[0; 8]);
    storage.write_at(&mut file, 0, &[1; 8]).unwrap();
    storage.write_at(&mut file, 4, &[2; 4]).unwrap();
    storage.set_len(&mut file, 6).unwrap();
    assert_eq!(after(&files, Keep::Everything, "x"), Some(vec![1, 1, 1, 1, 2, 2]));
    // First, second, cut: each kept or not, always in this order.
    let mut expected = BTreeSet::new();
    for kept in 0..8 {
        let mut bytes = vec![0; 8];
        if kept & 1 != 0 {
            bytes.fill(1);
        }
        if kept & 2 != 0 {
            bytes[4..].fill(2);
        }
        if kept & 4 != 0 {
            bytes.truncate(6);
        }
        expected.insert(Some(bytes));
    }
    assert_eq!(seeded(&files), expected);
}

// @spec NC-GYM-CARD-PROOF-510
#[test]
fn a_kept_piece_beyond_the_end_extends_the_file_to_its_own_end_over_zeros() {
    let (files, mut storage, mut file) = with_file(&[5; 3]);
    storage.write_at(&mut file, 2 * PAGE, &[7; 5]).unwrap();
    let mut extended = vec![0; 2 * PAGE as usize + 5];
    extended[..3].fill(5);
    extended[2 * PAGE as usize..].fill(7);
    assert!(seeded(&files) == BTreeSet::from([Some(vec![5; 3]), Some(extended)]));
}

// @spec NC-GYM-CARD-PROOF-346
#[test]
fn each_creation_rename_and_removal_since_the_last_sync_of_the_directory_is_kept_or_lost_on_its_own() {
    let files = LostWrites::new(Syncs::Honest);
    let mut storage = files.storage();
    for name in ["old", "gone"] {
        storage.open(&path(name), OpenMode::CreateTruncate).unwrap();
    }
    storage.sync_dir(Path::new("/sim")).unwrap();
    storage.open(&path("made"), OpenMode::CreateTruncate).unwrap();
    storage.rename(&path("old"), &path("renamed")).unwrap();
    storage.remove(&path("gone")).unwrap();
    assert_eq!(files.names(), names(&["made", "renamed"]));
    let mut expected = BTreeSet::new();
    for kept in 0..8 {
        let mut left = vec![if kept & 1 != 0 { "renamed" } else { "old" }];
        left.extend((kept & 2 != 0).then_some("made"));
        left.extend((kept & 4 == 0).then_some("gone"));
        left.sort_unstable();
        expected.insert(names(&left));
    }
    assert_eq!(seeded_names(&files), expected);
    assert_eq!(files.after_cut(Keep::Nothing).names(), names(&["gone", "old"]));
    assert_eq!(files.after_cut(Keep::Everything).names(), names(&["made", "renamed"]));
    storage.sync_dir(Path::new("/sim")).unwrap();
    assert_eq!(seeded_names(&files), BTreeSet::from([names(&["made", "renamed"])]));
}

// @spec NC-GYM-CARD-PROOF-511
#[test]
fn a_kept_rename_of_a_lost_creation_leaves_the_file_under_its_new_name() {
    let files = LostWrites::new(Syncs::Honest);
    let mut storage = files.storage();
    let mut file = storage.open(&path("x.tmp"), OpenMode::CreateTruncate).unwrap();
    storage.write_at(&mut file, 0, &[3; 9]).unwrap();
    storage.sync_data(&mut file).unwrap();
    storage.rename(&path("x.tmp"), &path("x")).unwrap();
    let mut renamed = 0;
    for seed in 0..SEEDS {
        let left = files.after_cut(Keep::Seeded(seed));
        if left.names() == names(&["x"]) {
            renamed += 1;
            assert_eq!(left.read(&path("x")), Some(vec![3; 9]));
        }
    }
    // The rename is kept in half of the cuts, whatever becomes of the creation. Were it lost with the creation,
    // it would be a quarter.
    assert!((SEEDS * 2 / 5..=SEEDS * 3 / 5).contains(&renamed), "{renamed} of {SEEDS}");
    assert_eq!(seeded_names(&files), BTreeSet::from([names(&[]), names(&["x"]), names(&["x.tmp"])]));
}

// @spec NC-GYM-CARD-PROOF-347
#[test]
fn a_synced_file_can_lose_its_name_until_its_directory_is_synced() {
    let files = LostWrites::new(Syncs::Honest);
    let mut storage = files.storage();
    let mut file = storage.open(&path("x"), OpenMode::CreateTruncate).unwrap();
    storage.write_at(&mut file, 0, &[3; 9]).unwrap();
    storage.sync_data(&mut file).unwrap();
    assert_eq!(after(&files, Keep::Nothing, "x"), None);
    assert_eq!(seeded(&files), BTreeSet::from([None, Some(vec![3; 9])]));
    storage.sync_dir(Path::new("/sim")).unwrap();
    assert_eq!(after(&files, Keep::Nothing, "x"), Some(vec![3; 9]));
    storage.rename(&path("x"), &path("y")).unwrap();
    storage.sync_data(&mut file).unwrap();
    assert_eq!(files.after_cut(Keep::Nothing).names(), names(&["x"]), "nor does it make a rename durable");
}

// @spec NC-GYM-CARD-PROOF-348
#[test]
fn a_started_writeback_makes_nothing_durable() {
    let (files, mut storage, mut file) = with_file(&[1; 10]);
    storage.write_at(&mut file, 0, &[2; 10]).unwrap();
    storage.start_writeback(&mut file).unwrap();
    assert_eq!(after(&files, Keep::Nothing, "x"), Some(vec![1; 10]));
    assert_eq!(seeded(&files).len(), 2);
}

// @spec NC-GYM-CARD-PROOF-357
#[test]
fn a_model_that_ignores_syncs_loses_synced_content_but_keeps_synced_names() {
    let files = LostWrites::new(Syncs::Ignored);
    let mut storage = files.storage();
    let mut file = storage.open(&path("x"), OpenMode::CreateTruncate).unwrap();
    storage.write_at(&mut file, 0, &[3; 9]).unwrap();
    storage.sync_data(&mut file).unwrap();
    let mut sink = files.sink(Path::new(EGRESS));
    sink.push(&[WireRecord::zeroed(); 2]).unwrap();
    assert_eq!(sink.sync().unwrap(), 2, "the caller is told that it worked");
    storage.sync_dir(Path::new("/sim")).unwrap();
    let left = files.after_cut(Keep::Nothing);
    assert_eq!((left.read(&path("x")), left.read(Path::new(EGRESS))), (Some(vec![]), Some(vec![])));
}

// The survivor of a cut is what the next start works on, so it has to behave as a file system itself.
// @spec NC-GYM-CARD-PROOF-344
#[test]
fn everything_left_after_a_cut_is_durable_and_the_seam_answers_as_the_file_system_does() {
    let (files, mut storage, mut file) = with_file(&[1; 10]);
    storage.write_at(&mut file, 5, &[2; 10]).unwrap();
    let left = files.after_cut(Keep::Everything);
    assert_eq!(left.after_cut(Keep::Nothing).read(&path("x")), files.read(&path("x")));
    let mut storage = left.storage();
    assert!(storage.exists(&path("x")).unwrap() && !storage.exists(&path("y")).unwrap());
    for mode in [OpenMode::Read, OpenMode::ReadWrite] {
        assert_eq!(storage.open(&path("y"), mode).unwrap_err().kind(), std::io::ErrorKind::NotFound);
    }
    assert_eq!(storage.remove(&path("y")).unwrap_err().kind(), std::io::ErrorKind::NotFound);
    let mut file = storage.open(&path("x"), OpenMode::Read).unwrap();
    assert_eq!(storage.len(&mut file).unwrap(), 15);
    let mut bytes = [0; 4];
    storage.read_at(&mut file, 3, &mut bytes).unwrap();
    assert_eq!(bytes, [1, 1, 2, 2]);
    assert_eq!(storage.read_at(&mut file, 12, &mut bytes).unwrap_err().kind(), std::io::ErrorKind::UnexpectedEof);
}

// @spec NC-GYM-CARD-PROOF-349, NC-GYM-CARD-PROOF-770
#[test]
fn the_chosen_call_takes_effect_and_every_later_call_of_either_seam_fails() {
    let files = LostWrites::new(Syncs::Honest);
    let mut storage = files.storage();
    storage.sync_dir(Path::new("/sim")).unwrap();
    files.count_calls(Some(4));
    let mut sink = files.sink(Path::new(EGRESS));
    let mut file = storage.open(&path("x"), OpenMode::CreateTruncate).unwrap();
    sink.push(&[WireRecord::zeroed()]).unwrap();
    sink.push(&[]).unwrap();
    sink.sync().unwrap();
    sink.truncate(1).unwrap();
    assert!(!files.is_cut());
    assert!(storage.write_at(&mut file, 0, &[1; 4]).is_err(), "the caller never hears that the call was made");
    assert!(files.is_cut());
    assert!(storage.exists(&path("x")).is_err() && sink.push(&[WireRecord::zeroed()]).is_err() && sink.sync().is_err());
    assert_eq!(files.calls(), [
        Call::Storage(Method::Open(Mode::CreateTruncate), path("x")),
        // A push of nothing is no call.
        Call::SinkPush(EGRESS.into()),
        Call::SinkSync(EGRESS.into()),
        Call::SinkTruncate(EGRESS.into()),
        Call::Storage(Method::WriteAt, path("x")),
    ]);
    assert_eq!(after(&files, Keep::Everything, "x"), Some(vec![1; 4]));
    assert_eq!(files.after_cut(Keep::Everything).read(Path::new(EGRESS)), Some(vec![0; 128]));
}

// ---- The plan ---------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-PROOF-342, NC-GYM-CARD-PROOF-343
#[test]
fn power_cuts_run_over_a_stream_without_dead_letters_and_over_one_with_some_in_the_first_commit_of_each_restarted_run() {
    assert_eq!(STREAMS, ["short", "hostile-short"]);
    assert!(short_uncut().baseline.outputs.dlq.is_empty());
    let uncut = &hostile().1;
    let dead: Vec<u64> = uncut.baseline.timeline.epochs.iter().map(|e| e.dlq).collect();
    // The first commit of each restarted run counts new ones.
    assert!(uncut.restarts.iter().all(|r| dead[r.from as usize] > dead[r.from as usize - 1]), "{dead:?}");
}

// @spec NC-GYM-CARD-PROOF-355
#[test]
fn the_first_control_has_one_more_case_per_cut_which_loses_the_names_of_the_sinks_alone() {
    for variant in [Variant::Sweep, Variant::SyncsIgnored] {
        assert!(power_cases("short", variant, 0, 7, Scale::Fast).iter().all(|c| !matches!(c.keep, Keep::ButCreations(_))));
    }
    let cases = power_cases("short", Variant::NamesNotSynced, 0, 7, Scale::Fast);
    let directed: Vec<u64> = cases.iter().filter(|c| c.keep == Keep::ButCreations(&[EGRESS, DLQ])).map(|c| c.cut).collect();
    assert_eq!((cases.len(), directed), (7 * 6, (0..7).collect()));
}

// @spec NC-GYM-CARD-PROOF-349, NC-GYM-CARD-PROOF-350, NC-GYM-CARD-PROOF-512, NC-GYM-CARD-PROOF-457
#[test]
fn every_call_is_cut_with_all_lost_all_kept_and_three_eight_or_64_mixed_subsets() {
    let mut smaller: Vec<PowerCase> = Vec::new();
    for (scale, mixed) in SCALES.into_iter().zip([3, 8, 64]) {
        let cases = power_cases("short", Variant::Sweep, 0, 7, scale);
        for cut in 0..7 {
            let keeps: Vec<Keep> = cases.iter().filter(|c| c.cut == cut).map(|c| c.keep).collect();
            let of = |k: Keep| keeps.iter().filter(|x| **x == k).count();
            assert_eq!((keeps.len(), of(Keep::Nothing), of(Keep::Everything)), (mixed + 2, 1, 1), "{scale:?}, call {cut}");
            let seeds: BTreeSet<u64> = keeps.iter().filter_map(|k| if let Keep::Seeded(s) = k { Some(*s) } else { None }).collect();
            assert_eq!(seeds.len(), mixed);
        }
        assert_eq!(cases.len(), 7 * (mixed + 2));
        assert_eq!(cases.iter().map(|c| &c.id).collect::<BTreeSet<_>>().len(), cases.len());
        assert!(smaller.iter().all(|c| cases.contains(c)), "{scale:?} runs every case of the smaller scale");
        smaller = cases;
    }
}

/// The report of the suite at scale `fast`, made once.
fn fast_report() -> &'static SuiteReport {
    static REPORT: OnceLock<SuiteReport> = OnceLock::new();
    REPORT.get_or_init(|| power(&context("power-suite", Scale::Fast)).unwrap())
}

/// The fixture with dead letters, and its uncut runs.
fn hostile() -> &'static (SweepStream, Uncut) {
    static HOSTILE: OnceLock<(SweepStream, Uncut)> = OnceLock::new();
    HOSTILE.get_or_init(|| {
        let stream = Stream::load("hostile-short", &super::scratch("hostile-short")).unwrap();
        let stream = SweepStream::new("hostile-short", stream.manifest, stream.records).unwrap();
        let uncut = uncut(&stream, Variant::Sweep, HANG_LIMIT).unwrap();
        (stream, uncut)
    })
}

fn short_uncut() -> &'static Uncut {
    static UNCUT: OnceLock<Uncut> = OnceLock::new();
    UNCUT.get_or_init(|| uncut(short(), Variant::Sweep, HANG_LIMIT).unwrap())
}

// @spec NC-GYM-CARD-PROOF-349
#[test]
fn the_calls_to_cut_after_are_those_of_the_storage_and_the_syncs_of_both_sinks() {
    let calls = &short_uncut().calls;
    let storage: Vec<(Method, PathBuf)> = calls.iter().filter_map(|c| if let Call::Storage(m, p) = c { Some((m.clone(), p.clone())) } else { None }).collect();
    // Before the pipeline: `start` looks for the two images, creates the sinks and syncs their directory.
    let created = |p: &str| [(Method::Exists, p.into()), (Method::Open(Mode::CreateTruncate), p.into())];
    let mut before: Vec<(Method, PathBuf)> = ["/sim/sp.a", "/sim/sp.b"].map(|p| (Method::Open(Mode::Read), p.into())).into();
    before.extend(created(EGRESS).into_iter().chain(created(DLQ)).chain([(Method::SyncDir, "/sim".into())]));
    assert_eq!(storage[..7], before);
    let simulated: Vec<(Method, PathBuf)> = short_reference().baseline.log.iter().map(|o| (o.method.clone(), o.path.clone())).collect();
    assert_eq!(storage[7..], simulated, "the store makes the same calls as over the simulator");
    // One of each sink at each of 9 commits and at the end of the stream.
    for sink in [EGRESS, DLQ] {
        assert_eq!(calls.iter().filter(|c| **c == Call::SinkSync(sink.into())).count(), 10, "{sink}");
    }
    assert_eq!(short_uncut().baseline.outputs, short_reference().baseline.outputs);
}

// @spec NC-GYM-CARD-PROOF-351, NC-GYM-CARD-PROOF-352
#[test]
fn a_cut_inside_a_commit_allows_two_epochs_and_one_between_commits_only_the_closed_one() {
    let storage = |m: Method, p: &str| Call::Storage(m, p.into());
    let sync = |p: &str| Call::SinkSync(p.into());
    let calls = [
        // A restore: 0 and 1.
        storage(Method::Remove, "/sim/sp.a.tmp"),
        storage(Method::Open(Mode::Read), "/sim/sp.a"),
        // A creation: 2 to 9.
        sync(EGRESS),
        sync(DLQ),
        storage(Method::Exists, "/sim/sp.a"),
        storage(Method::Open(Mode::CreateTruncate), "/sim/sp.a.tmp"),
        storage(Method::WriteAt, "/sim/sp.a.tmp"),
        storage(Method::SyncData, "/sim/sp.a.tmp"),
        storage(Method::Rename("/sim/sp.a".into()), "/sim/sp.a.tmp"),
        storage(Method::SyncDir, "/sim"),
        // A commit in place: 10 to 17.
        sync(EGRESS),
        sync(DLQ),
        storage(Method::Exists, "/sim/sp.b"),
        storage(Method::Open(Mode::ReadWrite), "/sim/sp.b"),
        storage(Method::WriteAt, "/sim/sp.b"),
        storage(Method::SyncData, "/sim/sp.b"),
        storage(Method::WriteAt, "/sim/sp.b"),
        storage(Method::SyncData, "/sim/sp.b"),
        // The end of the stream: 18 and 19.
        sync(EGRESS),
        sync(DLQ),
    ];
    // At the syncs of the sinks nothing of the new epoch has been written.
    for (cut, expected) in [(0..4, 0..=0), (4..9, 0..=1), (9..12, 1..=1), (12..17, 1..=2), (17..20, 2..=2)] {
        for cut in cut {
            assert_eq!(allowed_survivors(&calls, cut), expected, "call {cut}: {:?}", calls[cut as usize]);
        }
    }
}

// @spec NC-GYM-CARD-PROOF-351, NC-GYM-CARD-PROOF-352
#[test]
fn a_restart_from_an_epoch_the_cut_does_not_allow_or_from_no_epoch_at_all_fails() {
    let timeline = &short_reference().baseline.timeline;
    let offset = |g: usize| if g == 0 { 0 } else { timeline.epochs[g - 1].ingress };
    let holds = |allowed, seek| {
        let mut result = CaseResult::new("made", &[SURVIVOR]);
        judge_survivor(allowed, timeline, &Observed { last_seek: seek, ..good() }, &mut result);
        check(&result, SURVIVOR).unwrap().holds
    };
    assert!(holds(0..=0, Some(0)) && holds(0..=1, Some(0)) && holds(0..=1, Some(offset(1))) && holds(4..=4, Some(offset(4))));
    assert!(!holds(4..=4, Some(offset(3))) && !holds(4..=4, Some(offset(5))) && !holds(4..=5, Some(offset(3))) && !holds(1..=1, Some(0)));
    assert!(!holds(4..=4, Some(offset(4) + 1)) && !holds(0..=1, None));
    // Past the last barrier there is no epoch to resume from.
    assert!(holds(9..=10, Some(offset(9))) && !holds(10..=11, Some(offset(9))) && !holds(10..=11, None));
}

// @spec NC-GYM-CARD-PROOF-354
#[test]
fn both_sinks_and_their_names_are_durable_before_the_first_record_except_in_the_control_that_leaves_this_out() {
    for (variant, expected) in [(Variant::Sweep, vec![DLQ, EGRESS]), (Variant::SyncsIgnored, vec![DLQ, EGRESS]), (Variant::NamesNotSynced, vec![])] {
        let files = LostWrites::new(variant.syncs());
        begin(&files, short(), variant).unwrap();
        let left = files.after_cut(Keep::Nothing);
        assert_eq!(left.names(), expected.iter().map(PathBuf::from).collect::<Vec<_>>(), "{variant:?}");
    }
}

// ---- The sweep and its controls -----------------------------------------------------------------------

fn results(outcomes: &[PowerOutcome]) -> Vec<CaseResult> {
    outcomes.iter().map(|o| o.result.clone()).collect()
}

// @spec NC-GYM-CARD-PROOF-342, NC-GYM-CARD-PROOF-349, NC-GYM-CARD-PROOF-350, NC-GYM-CARD-PROOF-351, NC-GYM-CARD-PROOF-352, NC-GYM-CARD-PROOF-353, NC-GYM-CARD-PROOF-270, NC-GYM-CARD-PROOF-271, NC-GYM-CARD-PROOF-274, NC-GYM-CARD-PROOF-358, NC-GYM-CARD-PROOF-845
#[test]
fn short_survives_a_power_cut_after_every_call_whatever_is_kept_of_the_unsynced_effects() {
    let outcomes = sweep(short(), short_uncut(), Variant::Sweep, Scale::Fast, in_turn);
    let restarted: usize = short_uncut().restarts.iter().map(|r| r.calls.len()).sum();
    assert_eq!(outcomes.len(), (short_uncut().calls.len() + restarted) * 5);
    let results = results(&outcomes);
    assert_eq!(failures(&results), Vec::<String>::new());
    for result in &results {
        made_checks(result, &[SURVIVOR, FINISHES, NO_HANG, OUTPUTS, INVARIANTS]);
        assert_eq!(result.faults, [("power cut".to_owned(), true)]);
        assert!(result.partitions.len() == 2 && result.partitions[0] != result.partitions[1]);
        // The run that is cut has the partition of the number of the call, in every one of the three runs.
        let call: usize = result.id.rsplitn(3, ':').nth(1).unwrap().parse().unwrap();
        assert_eq!(result.partitions[0], PARTITIONS[call % 4], "{}", result.id);
    }
    assert!(outcomes.iter().all(|o| !o.broke && !o.sink_short));
    assert_eq!(landed_gaps(&results, &["power cut".to_owned()]), Vec::<String>::new());
    assert_eq!(control_gaps(Variant::Sweep, &outcomes), Vec::<String>::new());
}

// @spec NC-GYM-CARD-PROOF-358
#[test]
fn a_cut_after_a_call_the_run_never_makes_has_not_landed_and_fails_its_case() {
    let case = PowerCase { id: "short:never".into(), variant: Variant::Sweep, from: 0, cut: 1 << 40, keep: Keep::Nothing };
    let outcome = run_case(short(), short_uncut(), &case, HANG_LIMIT);
    assert_eq!(outcome.result.faults, [("power cut".to_owned(), false)]);
    assert!(!outcome.result.passed());
}

/// `short` without its first CHECKPOINT.
fn edited() -> SweepStream {
    super::edited("short-without-first-checkpoint", without_first_checkpoint(&short().records))
}

// @spec NC-GYM-CARD-PROOF-355
#[test]
fn the_edited_stream_lacks_exactly_the_first_checkpoint() {
    let mut expected = short().records.to_vec();
    let first = expected.iter().position(|r| r.status_flag == status::CHECKPOINT).unwrap();
    expected.remove(first);
    assert!(*without_first_checkpoint(&short().records) == *expected);
}

// @spec NC-GYM-CARD-PROOF-513
#[test]
fn a_first_commit_that_counts_no_egress_is_a_gap_and_that_of_the_edited_stream_counts_some() {
    // The first commit of a well-formed stream follows the openings.
    assert!(first_commit_gap(&short_reference().baseline.timeline).is_some());
    let edited = uncut(&edited(), Variant::NamesNotSynced, HANG_LIMIT).unwrap();
    assert_eq!(edited.baseline.timeline.epochs.len(), 8);
    assert!(edited.baseline.timeline.epochs[0].egress > 0);
    assert_eq!(first_commit_gap(&edited.baseline.timeline), None);
}

// @spec NC-GYM-CARD-PROOF-355, NC-GYM-CARD-PROOF-356, NC-GYM-CARD-PROOF-514
#[test]
fn a_sink_whose_name_was_never_synced_is_lost_at_some_cut_and_the_restart_says_so_or_ends_right() {
    let stream = edited();
    let uncut = uncut(&stream, Variant::NamesNotSynced, HANG_LIMIT).unwrap();
    let outcomes = sweep(&stream, &uncut, Variant::NamesNotSynced, Scale::Fast, in_turn);
    assert_eq!(outcomes.len(), uncut.calls.len() * 6);
    assert_eq!(control_gaps(Variant::NamesNotSynced, &outcomes), Vec::<String>::new());
    assert!(outcomes.iter().any(|o| o.sink_short));
    let results = results(&outcomes);
    assert_eq!(failures(&results), Vec::<String>::new());
    for result in &results {
        made_checks(result, &[SHORT_OR_RIGHT]);
        assert_eq!(result.faults, [(Variant::NamesNotSynced.fault().to_owned(), true)]);
    }
}

// @spec NC-GYM-CARD-PROOF-357, NC-GYM-CARD-PROOF-514
#[test]
fn a_model_whose_syncs_do_nothing_breaks_a_requirement_of_the_sweep() {
    let uncut = uncut(short(), Variant::SyncsIgnored, HANG_LIMIT).unwrap();
    let outcomes = sweep(short(), &uncut, Variant::SyncsIgnored, Scale::Fast, in_turn);
    assert!(outcomes.iter().any(|o| o.broke));
    assert_eq!(control_gaps(Variant::SyncsIgnored, &outcomes), Vec::<String>::new());
    let results = results(&outcomes);
    // What broke is what the control is for: it fails neither the case nor the suite.
    assert_eq!(failures(&results), Vec::<String>::new());
    assert!(results.iter().all(|r| r.faults == [(Variant::SyncsIgnored.fault().to_owned(), true)]));
}

// @spec NC-GYM-CARD-PROOF-355, NC-GYM-CARD-PROOF-357
#[test]
fn a_control_that_shows_nothing_is_a_gap() {
    let outcome = |variant, sink_short, broke| PowerOutcome { variant, keep: Keep::Nothing, loss: Loss::default(), result: CaseResult::default(), sink_short, broke, at_stake: true };
    for variant in [Variant::NamesNotSynced, Variant::SyncsIgnored] {
        assert_eq!(control_gaps(variant, &[]).len(), 1, "{variant:?}");
        assert_eq!(control_gaps(variant, &[outcome(variant, false, false)]).len(), 1, "{variant:?}");
    }
    assert!(control_gaps(Variant::NamesNotSynced, &[outcome(Variant::NamesNotSynced, false, false), outcome(Variant::NamesNotSynced, true, false)]).is_empty());
    assert!(control_gaps(Variant::SyncsIgnored, &[outcome(Variant::SyncsIgnored, false, true)]).is_empty());
}

// @spec NC-GYM-CARD-PROOF-353
#[test]
fn a_cut_judged_against_outputs_with_one_other_byte_fails() {
    let mut uncut = short_uncut().clone();
    let case = power_cases("short", Variant::Sweep, 0, uncut.calls.len() as u64, Scale::Fast).into_iter().find(|c| c.cut == 50).unwrap();
    assert!(run_case(short(), &uncut, &case, HANG_LIMIT).result.passed());
    uncut.baseline.outputs.export[4200] ^= 1;
    let outcome = run_case(short(), &uncut, &case, HANG_LIMIT);
    assert_eq!(super::broken(&outcome.result), [OUTPUTS]);
    assert!(outcome.broke);
}

// @spec NC-GYM-CARD-PROOF-356
#[test]
fn an_error_other_than_a_short_sink_does_not_excuse_a_restart_of_the_first_control() {
    use nc_gym_card::proof::power::judge_short_or_right;
    let outputs = super::outputs();
    let judged = |observed: &Observed| {
        let mut result = CaseResult::new("made", &[SHORT_OR_RIGHT]);
        judge_short_or_right(&outputs, observed, &mut result);
        result.passed()
    };
    let failed = |code| Observed { ending: Ending::Failed(NcError::new(code, "made")), ..good() };
    assert!(judged(&good()) && judged(&failed("NC-E-SINK-SHORT")));
    assert!(!judged(&failed("NC-E-SAVEPOINT-INVALID")) && !judged(&Observed { ending: Ending::Hung, ..good() }));
    let mut other = good();
    other.outputs.egress[3] ^= 1;
    assert!(!judged(&other));
}

fn made(cut: u64, keep: Keep) -> PowerCase {
    PowerCase { id: "short:made".into(), variant: Variant::Sweep, from: 0, cut, keep }
}

// @spec NC-GYM-CARD-PROOF-350
#[test]
fn what_a_case_keeps_decides_where_its_restart_begins() {
    let rename = short_uncut().calls.iter().position(|c| matches!(c, Call::Storage(Method::Rename(_), _))).unwrap() as u64;
    let lives = |keep| {
        let result = run_case(short(), short_uncut(), &made(rename, keep), HANG_LIMIT).result;
        assert!(result.passed(), "{:?}", result.failures());
        (result.resumed, result.fresh)
    };
    assert_eq!((lives(Keep::Nothing), lives(Keep::Everything)), ((0, 1), (1, 0)));
}

// @spec NC-GYM-CARD-PROOF-351, NC-GYM-CARD-PROOF-352
#[test]
fn the_survivor_of_a_case_is_held_to_the_calls_of_the_uncut_run() {
    let mut uncut = short_uncut().clone();
    let syncs: Vec<usize> = (0..uncut.calls.len()).filter(|&i| uncut.calls[i] == Call::SinkSync(EGRESS.into())).collect();
    // One commit fewer, as far as the calls tell.
    uncut.calls[syncs[0]] = Call::Storage(Method::Exists, path("sp.a"));
    let last_of_third_commit = made(syncs[3] as u64 - 1, Keep::Nothing);
    assert!(run_case(short(), short_uncut(), &last_of_third_commit, HANG_LIMIT).result.passed());
    assert_eq!(super::broken(&run_case(short(), &uncut, &last_of_third_commit, HANG_LIMIT).result), [SURVIVOR]);
}

// @spec NC-GYM-CARD-PROOF-357
#[test]
fn a_cut_that_loses_nothing_breaks_nothing_in_the_model_whose_syncs_do_nothing() {
    let uncut = uncut(short(), Variant::SyncsIgnored, HANG_LIMIT).unwrap();
    let cases = power_cases("short", Variant::SyncsIgnored, 0, uncut.calls.len() as u64, Scale::Fast);
    for case in cases.into_iter().filter(|c| c.keep == Keep::Everything) {
        assert!(!run_case(short(), &uncut, &case, HANG_LIMIT).broke, "{}", case.id);
    }
}

// @spec NC-GYM-CARD-PROOF-355
#[test]
fn the_directed_subset_loses_the_creations_it_names_and_nothing_else() {
    let files = LostWrites::new(Syncs::Honest);
    let mut storage = files.storage();
    let mut file = storage.open(&path("x"), OpenMode::CreateTruncate).unwrap();
    storage.write_at(&mut file, 0, &[1; 5]).unwrap();
    for sink in [EGRESS, DLQ] {
        files.sink(Path::new(sink)).push(&[WireRecord::zeroed()]).unwrap();
    }
    let left = files.after_cut(Keep::ButCreations(&[EGRESS]));
    assert_eq!(left.names(), [PathBuf::from(DLQ), path("x")]);
    assert_eq!((left.read(&path("x")), left.read(Path::new(DLQ))), (Some(vec![1; 5]), Some(vec![0; 128])));
}

// @spec NC-GYM-CARD-PROOF-345
#[test]
fn cutting_an_existing_file_at_its_opening_is_a_length_change_that_can_be_lost() {
    let (files, mut storage, _) = with_file(&[1; 10]);
    storage.open(&path("x"), OpenMode::CreateTruncate).unwrap();
    assert_eq!(files.read(&path("x")), Some(vec![]));
    assert_eq!(seeded(&files), BTreeSet::from([Some(vec![]), Some(vec![1; 10])]));
}

// @spec NC-GYM-CARD-PROOF-358, NC-GYM-CARD-PROOF-513, NC-GYM-CARD-PROOF-355, NC-GYM-CARD-PROOF-357
#[test]
fn the_suite_fails_for_cuts_that_did_not_land_a_control_that_shows_nothing_and_a_first_commit_without_egress() {
    let outcome = |id: &str, variant: Variant, keep| PowerOutcome {
        variant,
        keep,
        loss: Loss { content: vec![EGRESS.into(), DLQ.into()], pushed: vec![EGRESS.into(), DLQ.into()], names: true, content_kept: true, names_kept: true },
        result: CaseResult { id: id.to_owned(), faults: vec![(variant.fault().to_owned(), true)], ..CaseResult::default() },
        sink_short: variant == Variant::NamesNotSynced,
        broke: variant == Variant::SyncsIgnored,
        at_stake: true,
    };
    let all = || {
        [
            outcome("s:cut:0:nothing", Variant::Sweep, Keep::Nothing),
            outcome("s:names:0:nothing", Variant::NamesNotSynced, Keep::Nothing),
            outcome("s:syncs:0:nothing", Variant::SyncsIgnored, Keep::Nothing),
            outcome("s:cut:0:mixed-0", Variant::Sweep, Keep::Seeded(0)),
        ]
    };
    let plan = Plan::from([("s:cut".to_owned(), 2), ("s:names".to_owned(), 1), ("s:syncs".to_owned(), 1)]);
    let suite_failures = |outcomes: &[PowerOutcome], first: &_| suite_failures(outcomes, first, &plan);
    let mut timeline = short_uncut().baseline.timeline.clone();
    timeline.epochs.remove(0);
    assert_eq!(suite_failures(&all(), &timeline), Vec::<String>::new());

    let one = |failures: Vec<String>, what: &str| assert!(failures.len() == 1 && failures[0].contains(what), "{what}: {failures:?}");
    for n in 0..3 {
        let mut lost = all();
        lost[n].result.faults[0].1 = false;
        one(suite_failures(&lost, &timeline), lost[n].variant.fault());
    }
    let mut silent = all();
    silent[1].sink_short = false;
    one(suite_failures(&silent, &timeline), "NC-E-SINK-SHORT");
    let mut harmless = all();
    harmless[2].broke = false;
    one(suite_failures(&harmless, &timeline), "syncs");
    // A kind of loss that no cut of the sweep made; a control that made it does not count.
    let without: [(&str, fn(&mut Loss)); 5] = [
        ("nothing kept, names lost", |l| l.names = false),
        ("mixed, names lost and names kept", |l| l.names_kept = false),
        ("mixed, content lost and content kept", |l| l.content_kept = false),
        ("DLQ records lost", |l| l.pushed.truncate(1)),
        ("egress records lost", |l| drop(l.pushed.remove(0))),
    ];
    for (what, take) in without {
        let mut idle = all();
        idle.iter_mut().filter(|o| o.variant == Variant::Sweep).for_each(|o| take(&mut o.loss));
        assert!(suite_failures(&idle, &timeline).iter().any(|f| f.contains(what)), "{what}");
    }
    let mut twice = all();
    twice[3].result.id = "s:cut:0:nothing".to_owned();
    one(suite_failures(&twice, &timeline), "s:cut: required 2");
    one(suite_failures(&all(), &short_uncut().baseline.timeline), "egress");
}

// @spec NC-GYM-CARD-PROOF-776
#[test]
fn what_a_cut_took_and_spared_is_read_off_the_files_and_names_it_left() {
    let (files, mut storage, mut file) = with_file(&[1; 10]);
    storage.write_at(&mut file, 0, &[2; 4]).unwrap();
    storage.open(&path("y"), OpenMode::CreateTruncate).unwrap();
    let loss = |keep| files.loss(&files.after_cut(keep));
    assert_eq!(loss(Keep::Nothing), Loss { content: vec![path("x")], names: true, ..Loss::default() });
    assert_eq!(loss(Keep::Everything), Loss { content_kept: true, names_kept: true, ..Loss::default() });
}

// @spec NC-GYM-CARD-PROOF-776
#[test]
fn a_sink_has_lost_a_record_only_if_one_that_a_push_wrote_is_missing() {
    let files = LostWrites::new(Syncs::Honest);
    let (mut storage, mut sink) = (files.storage(), files.sink(Path::new(DLQ)));
    sink.push(&[WireRecord::zeroed()]).unwrap();
    sink.sync().unwrap();
    storage.sync_dir(Path::new("/sim")).unwrap();
    files.append_durable(Path::new(DLQ), &[7; 200]);
    let loss = |keep| files.loss(&files.after_cut(keep));
    // The cut undoes the cutting of the tail, and no record is lost with it.
    sink.truncate(1).unwrap();
    assert_eq!(loss(Keep::Nothing), Loss { content: vec![DLQ.into()], ..Loss::default() });
    // The tail lies where the record was.
    sink.push(&[WireRecord::zeroed()]).unwrap();
    assert_eq!(loss(Keep::Nothing), Loss { content: vec![DLQ.into()], pushed: vec![DLQ.into()], ..Loss::default() });
    assert_eq!(loss(Keep::Everything), Loss { content_kept: true, ..Loss::default() });
    sink.sync().unwrap();
    assert_eq!(loss(Keep::Nothing), Loss::default());
    // Of two sinks only the one whose record is missing.
    files.sink(Path::new(EGRESS)).push(&[WireRecord::zeroed()]).unwrap();
    assert_eq!(loss(Keep::Nothing).pushed, [PathBuf::from(EGRESS)]);
}

// @spec NC-GYM-CARD-PROOF-775
#[test]
fn a_cut_that_was_to_keep_nothing_and_kept_something_or_the_reverse_has_not_landed() {
    let clean = Loss::default;
    assert!(kept_as_planned(Keep::Nothing, &Loss { content: vec![path("x")], names: true, ..clean() }));
    assert!(!kept_as_planned(Keep::Nothing, &Loss { content_kept: true, ..clean() }) && !kept_as_planned(Keep::Nothing, &Loss { names_kept: true, ..clean() }));
    assert!(kept_as_planned(Keep::Everything, &Loss { content_kept: true, names_kept: true, ..clean() }));
    assert!(!kept_as_planned(Keep::Everything, &Loss { names: true, ..clean() }) && !kept_as_planned(Keep::Everything, &Loss { content: vec![path("x")], ..clean() }));
    assert!(kept_as_planned(Keep::Seeded(3), &Loss { content: vec![path("x")], content_kept: true, ..clean() }));
}

// @spec NC-GYM-CARD-PROOF-772
#[test]
fn the_cuts_the_calls_fix_are_those_planned_for_the_first_run_and_both_restarted_ones_and_one_missing_is_a_gap() {
    let run_of = |r: &CaseResult| r.id.rsplitn(3, ':').last().unwrap().to_owned();
    for scale in SCALES {
        for variant in [Variant::Sweep, Variant::SyncsIgnored, Variant::NamesNotSynced] {
            let mut uncut = short_uncut().clone();
            if variant != Variant::Sweep {
                uncut.restarts.clear();
            }
            let plan = planned_cuts("short", variant, &uncut, scale);
            assert_eq!(plan.len(), if variant == Variant::Sweep { 3 } else { 1 });
            let mut ran: Vec<CaseResult> = uncut.cases("short", variant, scale).iter().map(|c| CaseResult::new(c.id.as_str(), &[])).collect();
            assert_eq!(plan_gaps(&ran, &plan, run_of), Vec::<String>::new(), "{variant:?} {scale:?}");
            ran.pop();
            assert_eq!(plan_gaps(&ran, &plan, run_of).len(), 1);
        }
    }
    // A sweep that lost a restarted run is noticed.
    let mut uncut = short_uncut().clone();
    uncut.restarts.pop();
    let ran: Vec<CaseResult> = uncut.cases("short", Variant::Sweep, Scale::Fast).iter().map(|c| CaseResult::new(c.id.as_str(), &[])).collect();
    assert_eq!(plan_gaps(&ran, &planned_cuts("short", Variant::Sweep, &uncut, Scale::Fast), run_of).len(), 1);
}

// @spec NC-GYM-CARD-PROOF-846
#[test]
fn a_run_that_makes_other_calls_in_one_of_the_four_partitions_is_a_gap() {
    assert_eq!((&short_uncut().gaps, &hostile().1.gaps), (&vec![], &vec![]));
    let calls = &short_uncut().calls;
    let mut made: Vec<Vec<Call>> = vec![calls.clone(); 4];
    assert_eq!(call_gaps(&made), Vec::<String>::new());
    made[2].pop();
    made[1].swap(0, calls.len() - 1);
    let gaps = call_gaps(&made);
    assert!(gaps.len() == 2 && gaps[0].contains("[2, 1]") && gaps[1].contains("[1, 1, 1]"), "{gaps:?}");
}

// @spec NC-GYM-CARD-PROOF-849, NC-GYM-CARD-PROOF-850
#[test]
fn calls_that_lack_a_commit_a_restarted_run_or_the_syncs_at_the_end_are_a_gap() {
    for uncut in [short_uncut(), &hostile().1] {
        assert_eq!(run_gaps(Variant::Sweep, uncut), Vec::<String>::new());
    }
    let last = short_uncut().calls.len() - 1;
    let broken: [(&str, &dyn Fn(&mut Uncut)); 7] = [
        ("commits", &|u| u.calls.truncate(last * 6 / 10)),
        // The last call of the last commit, before the two syncs.
        ("commits", &|u| drop(u.calls.drain(last - 20..last - 1))),
        ("commits", &|u| u.restarts[1].calls.truncate(40)),
        ("restarted", &|u| drop(u.restarts.pop())),
        ("restarted", &|u| u.restarts[1] = u.restarts[0].clone()),
        ("syncs", &|u| drop(u.calls.pop())),
        ("syncs", &|u| drop(u.restarts[0].calls.pop())),
    ];
    for (n, (what, take)) in broken.into_iter().enumerate() {
        let mut uncut = short_uncut().clone();
        take(&mut uncut);
        let gaps = run_gaps(Variant::Sweep, &uncut);
        assert!(gaps.iter().any(|gap| gap.contains(what)), "{n}: {gaps:?}");
    }
    // A control restarts no run.
    let control = Uncut { restarts: Vec::new(), ..short_uncut().clone() };
    assert_eq!(run_gaps(Variant::SyncsIgnored, &control), Vec::<String>::new());
}

// @spec NC-GYM-CARD-PROOF-349, NC-GYM-CARD-PROOF-770
#[test]
fn a_restarted_run_is_cut_from_the_start_over_the_restore_and_the_cutting_of_both_tails_to_the_end_of_the_stream() {
    let (_, uncut) = hostile();
    assert_eq!(uncut.restarts.iter().map(|r| r.from).collect::<Vec<_>>(), [1, middle(uncut.baseline.timeline.epochs.len() as u64)]);
    for restarted in &uncut.restarts {
        let count = |wanted: fn(&Call) -> bool| restarted.calls.iter().filter(|c| wanted(c)).count();
        assert_eq!(count(|c| *c == Call::SinkTruncate(EGRESS.into())), 1);
        assert_eq!(count(|c| *c == Call::SinkTruncate(DLQ.into())), 1);
        // One sync of each sink for every commit that is left, and one at the end of the stream.
        let syncs = uncut.baseline.timeline.epochs.len() - restarted.from as usize + 1;
        assert_eq!((count(|c| *c == Call::SinkSync(EGRESS.into())), count(|c| *c == Call::SinkSync(DLQ.into()))), (syncs, syncs));
        assert_eq!(restarted.calls.last(), Some(&Call::SinkSync(DLQ.into())));
        assert!(count(|c| *c == Call::SinkPush(DLQ.into())) > 0);
        let commit = restarted.calls.iter().position(|c| *c == Call::SinkSync(DLQ.into())).unwrap();
        let first: Vec<&Call> = restarted.calls[commit + 1..].iter().take_while(|c| matches!(c, Call::Storage(..))).collect();
        // A creation from epoch 1 and a replacement from the middle one: 9 calls, the last two its rename and the sync of its name.
        assert!(first.len() == 9 && matches!(first[7..], [Call::Storage(Method::Rename(_), _), Call::Storage(Method::SyncDir, _)]), "the whole commit: {first:?}");
        // Both sinks hold more than the epoch counts.
        let epoch = &uncut.baseline.timeline.epochs[restarted.from as usize - 1];
        let length = |sink: &str| restarted.left.read(Path::new(sink)).unwrap().len() as u64;
        assert_eq!((length(EGRESS), length(DLQ)), (epoch.egress * 128 + 53 * 8, epoch.dlq * 128 + 53 * 8));
    }
}

// @spec NC-GYM-CARD-PROOF-343, NC-GYM-CARD-PROOF-349, NC-GYM-CARD-PROOF-351, NC-GYM-CARD-PROOF-352, NC-GYM-CARD-PROOF-353, NC-GYM-CARD-PROOF-770, NC-GYM-CARD-PROOF-776
#[test]
fn a_stream_with_dead_letters_survives_a_power_cut_in_two_restarted_runs_with_records_of_both_sinks_at_stake() {
    let (stream, whole) = hostile();
    // The cuts of the first run are those of the suite's own test.
    let uncut = Uncut { calls: Vec::new(), ..whole.clone() };
    let outcomes = sweep(stream, &uncut, Variant::Sweep, Scale::Fast, in_turn);
    assert_eq!(failures(&results(&outcomes)), Vec::<String>::new());
    for (what, made) in LOSSES.iter().filter(|(what, _)| what.contains("content lost") || what.contains("records lost")) {
        assert!(outcomes.iter().any(made), "{what}");
    }
    // Every cut leaves an epoch: the one the run started from or the one it commits.
    assert!(outcomes.iter().all(|o| (o.result.resumed, o.result.fresh) == (1, 0)));
}

// @spec NC-GYM-CARD-PROOF-514, NC-GYM-CARD-PROOF-358, NC-GYM-CARD-PROOF-458
#[test]
fn attack_power_finds_nothing_at_scale_fast_and_counts_the_cuts_of_its_controls_apart() {
    let report = fast_report();
    assert_eq!((report.cases_failed, &report.failures), (0, &vec![]));
    let kinds = [Variant::Sweep, Variant::NamesNotSynced, Variant::SyncsIgnored].map(Variant::fault);
    assert_eq!(report.faults.keys().map(String::as_str).collect::<BTreeSet<_>>(), BTreeSet::from(kinds));
    assert!(report.faults.values().all(|f| f.planned > 0 && f.planned == f.landed), "{:?}", report.faults);
    let names: BTreeSet<&str> = report.assertions.keys().map(String::as_str).collect();
    assert_eq!(names, CONDITIONAL.iter().copied().chain([NO_HANG]).collect());
    assert_eq!(report.assertions[NO_HANG].floor, report.cases_passed);
    assert!(report.assertions.values().all(|a| a.evaluated >= a.floor && a.floor > 0), "{:?}", report.assertions);
}

// @spec NC-GYM-CARD-PROOF-514
#[test]
fn the_report_of_attack_power_passes_and_prints_the_cuts_of_its_controls_apart() {
    let report = fast_report();
    let text = report.render();
    assert!(report.passed(), "{text}");
    for kind in [Variant::Sweep, Variant::NamesNotSynced, Variant::SyncsIgnored].map(Variant::fault) {
        assert!(text.lines().any(|line| line.contains(kind)), "{kind}: {text}");
    }
}
