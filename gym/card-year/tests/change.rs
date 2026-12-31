// lane: join
//! A year that changes its rules from version 4 to version 5 (`engine-design.md` §5.7, `mid-year-rule-specs.md`,
//! section `SWITCH`), over run directories and in memory: which constants and which chain a process gets, what `start`
//! refuses, and that a changed run leaves what a run of version 5 throughout leaves. Requirement ids `RUN-…` in messages
//! are `NC-GYM-CARD-ENGINE-RUN-…`.
use nanocrick::abi::{bytemuck, status};
use nanocrick::{FileSink, NcError, Pipeline, StateTable, StopReason, TickHandler, WireRecord};
use nc_dst::{SimSink, SimSource, SimStorage, SimWorld, SinkKind};
use nc_gym_card::proof::args::EpochSelection;
use nc_gym_card::proof::image::Image;
use nc_gym_card::proof::probe::{Probe, ProbeOptions};
use nc_gym_card::run::{
    applied_constants, assemble, check_images, check_inputs, run_constants, run_tag, stands_at_stop, start, Expected, Images, NoWrappers, Options, Outcome,
    Seams, Topology, Verdict, Wrappers,
};
use nc_gym_card::settle::Settlement;
use nc_gym_card::wire::RunParams;
use nc_gym_card::world::{generate, Manifest, WorldParams};
use nanocrick::savepoint::FsStorage;
use nanocrick::FileSource;
use sha2::{Digest, Sha256};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

// ---------------------------------------------------------------- the streams

fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("change-{name}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Every file of a directory with its bytes, `lock` aside, which a refused start may add.
fn files(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    let entries = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap()).filter(|e| e.file_type().unwrap().is_file());
    entries.map(|e| (e.file_name().into_string().unwrap(), std::fs::read(e.path()).unwrap())).filter(|(name, _)| name != "lock").collect()
}

fn copy(from: &Path, name: &str) -> PathBuf {
    let to = scratch(name);
    for (file, bytes) in files(from) {
        std::fs::write(to.join(file), bytes).unwrap();
    }
    to
}

/// Forty days of the set `limits`: 40 barriers and the last one, a settlement every six hours, limits from the
/// sixteenth day on. `limited` false: the same world in which no account gets a limit.
fn params(limited: bool) -> WorldParams {
    let mut params = WorldParams::limits();
    (params.accounts, params.end_date, params.settlement_period_s) = (10, params.start_date + 39, 21_600);
    for (name, value) in [("request_limit_first_day", "16"), ("request_limit_spread_days", "8"), ("cycle_day_max", "20"), ("hold_days", "5")] {
        params.set(name, value).unwrap();
    }
    params.set("request_limit_permille", if limited { "900" } else { "0" }).unwrap();
    params
}

/// A directory with that stream alone.
fn stream() -> &'static Path {
    static MADE: OnceLock<PathBuf> = OnceLock::new();
    MADE.get_or_init(|| {
        let dir = scratch("stream");
        std::fs::remove_dir(&dir).unwrap();
        generate(&params(true), &dir).unwrap();
        dir
    })
}

fn manifest(dir: &Path) -> Manifest {
    Manifest::read(&dir.join("ingress.manifest")).unwrap()
}

fn records(dir: &Path, file: &str) -> Vec<WireRecord> {
    std::fs::read(dir.join(file)).unwrap().chunks_exact(128).map(bytemuck::pod_read_unaligned).collect()
}

/// Puts other records in the place of the stream, with a manifest that describes them.
fn put_records(dir: &Path, stream: &[WireRecord]) {
    let bytes: Vec<u8> = stream.iter().flat_map(|r| bytemuck::bytes_of(r).to_vec()).collect();
    let mut m = manifest(dir);
    (m.ingress_bytes, m.ingress_sha256) = (bytes.len() as u64, Sha256::digest(&bytes).into());
    std::fs::write(dir.join("ingress.bin"), bytes).unwrap();
    std::fs::write(dir.join("ingress.manifest"), m.to_bytes()).unwrap();
}

/// The epoch of the last CHECKPOINT before the first record of kind 6, and of the first one after it.
fn around_the_first_limit() -> (u64, u64) {
    static FOUND: OnceLock<(u64, u64)> = OnceLock::new();
    *FOUND.get_or_init(|| {
        let all = records(stream(), "ingress.bin");
        let first = all.iter().position(|r| r.status_flag == status::NORMAL && r.category_code == 6).expect("the stream sets limits");
        let epoch = |r: &WireRecord| (r.status_flag == status::CHECKPOINT).then_some(r.sequence_id);
        let found = (all[..first].iter().rev().find_map(epoch).unwrap(), all[first..].iter().find_map(epoch).unwrap());
        assert!(found.0 > 14 && found.1 < 30, "{found:?}");
        found
    })
}

// ---------------------------------------------------------------- the options

fn throughout() -> Options {
    Options::default()
}

/// Version 4 up to this epoch.
fn first_part(epoch: u64) -> Options {
    Options { apply_version: Some(4), stop_at_epoch: Some(epoch), ..Options::default() }
}

fn in_partition(sizes: &[usize], options: Options) -> Options {
    Options { topology: Topology { partition: Some(sizes.to_vec()), ..Topology::default() }, ..options }
}

const OF_THREE: [&[usize]; 4] = [&[3], &[2, 1], &[1, 2], &[1, 1, 1]];
const OF_FOUR: [&[usize]; 8] = [&[4], &[3, 1], &[2, 2], &[1, 3], &[2, 1, 1], &[1, 2, 1], &[1, 1, 2], &[1, 1, 1, 1]];

fn run(dir: &Path, options: &Options) -> Outcome {
    let outcome = start(dir, options, &Expected::default(), &mut NoWrappers).unwrap_or_else(|e| panic!("{options:?}: {e}"));
    assert_eq!(outcome.verdict, Verdict::Pass, "{options:?}");
    outcome
}

/// Code name, exit code and message with which `check_inputs` and `start` both refuse, neither changing a file.
fn refused(dir: &Path, options: &Options) -> (&'static str, i32, String) {
    let before = files(dir);
    let by_inputs = check_inputs(dir, options).expect_err("check_inputs accepts it");
    let by_start = start(dir, options, &Expected::default(), &mut NoWrappers).expect_err("start accepts it");
    assert_eq!(files(dir), before, "{options:?}: a file changed");
    let told = |e: NcError| (e.code, e.exit_code, e.detail);
    let told_by_start = told(by_start);
    assert_eq!(told(by_inputs), told_by_start, "{options:?}");
    told_by_start
}

fn refuses_the_version(dir: &Path, options: &Options, part: &str) {
    let (code, exit, detail) = refused(dir, options);
    assert_eq!((code, exit), ("CARD-E-VERSION", 64), "{options:?}: {detail}");
    assert!(detail.contains(part), "{options:?}: {detail} does not say {part:?}");
}

/// The two sinks and the newest image of a directory, whichever of the two files holds it.
fn left(dir: &Path) -> (Vec<u8>, Vec<u8>, u64, Vec<u8>) {
    let (_, image) = nc_gym_card::proof::image::newest(dir).unwrap().expect("a valid image");
    let Image { header, slots, .. } = image;
    (std::fs::read(dir.join("egress.bin")).unwrap(), std::fs::read(dir.join("dlq.bin")).unwrap(), header.epoch_id, slots)
}

/// What an uninterrupted run of version 5 leaves.
fn whole() -> &'static (Vec<u8>, Vec<u8>, u64, Vec<u8>) {
    static MADE: OnceLock<(Vec<u8>, Vec<u8>, u64, Vec<u8>)> = OnceLock::new();
    MADE.get_or_init(|| {
        let dir = copy(stream(), "whole");
        run(&dir, &throughout());
        left(&dir)
    })
}

// ---------------------------------------------------------------- the constants

// @spec NC-GYM-CARD-ENGINE-RUN-211
#[test]
fn a_process_told_to_apply_version_4_to_a_stream_of_version_5_gets_the_constants_of_its_manifest_with_another_r_alone() {
    let m = manifest(stream());
    let own = run_constants(&m).unwrap();
    assert_eq!(own.rules_version(), 5);
    let four = applied_constants(&m, &Options { apply_version: Some(4), ..Options::default() }).unwrap();
    assert_eq!(*four.params(), RunParams { rules_version: 4, ..*own.params() });
    assert_eq!((four.run_tag(), four.slot_count()), (run_tag(&m), own.slot_count()));
    for apply_version in [None, Some(5)] {
        // Neither the stop nor the switch for comparisons has a say.
        for (stop_at_epoch, unchecked_change) in [(None, false), (Some(3), true)] {
            let options = Options { apply_version, stop_at_epoch, unchecked_change, ..Options::default() };
            assert_eq!(applied_constants(&m, &options).unwrap().params(), own.params(), "{options:?}");
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-211, NC-GYM-CARD-ENGINE-RUN-227
#[test]
fn the_version_before_is_admitted_for_a_manifest_of_version_5_alone() {
    let mut world = params(true);
    for named in 1..=5 {
        world.set_rules_version(named).unwrap();
        let mut m = manifest(stream());
        m.params = world.clone();
        world = params(true);
        for asked in [0, 1, 2, 3, 4, 5, 6, u32::MAX] {
            for unchecked_change in [false, true] {
                let options = Options { apply_version: Some(asked), unchecked_change, ..Options::default() };
                let given = applied_constants(&m, &options);
                if asked == named || (named, asked) == (5, 4) {
                    assert_eq!(given.unwrap().rules_version(), asked, "{asked} on {named}");
                } else {
                    let e = given.unwrap_err();
                    assert_eq!((e.code, e.exit_code), ("CARD-E-VERSION", 64), "{asked} on {named}: {e}");
                }
            }
        }
    }
}

// ---------------------------------------------------------------- the assembled pipeline

/// `assemble` over the stream in memory, and how often it called the tick function.
fn assembled(options: &Options) -> (Result<Pipeline, NcError>, u32) {
    let world = SimWorld::new();
    let seams = Seams {
        source: SimSource::new(&world, records(stream(), "ingress.bin").into()),
        egress: SimSink::new(&world, SinkKind::Egress),
        dlq: SimSink::new(&world, SinkKind::Dlq),
        storage: SimStorage::new(&world),
    };
    let calls = Cell::new(0);
    let wrap = |settlement: Settlement| {
        calls.set(calls.get() + 1);
        Ok(settlement)
    };
    let built = assemble(&manifest(stream()), options, Path::new("/change/sp"), seams, wrap);
    (built, calls.get())
}

// @spec NC-GYM-CARD-ENGINE-RUN-210, NC-GYM-CARD-ENGINE-RUN-212, NC-GYM-CARD-ENGINE-RUN-214, NC-GYM-CARD-ENGINE-RUN-215, NC-GYM-CARD-ENGINE-RUN-226
#[test]
fn the_assembled_chain_has_three_operators_for_version_4_and_four_for_version_5() {
    let four = Options { apply_version: Some(4), ..Options::default() };
    let five = [throughout(), Options { apply_version: Some(5), ..Options::default() }];
    let misfits: [&[usize]; 5] = [&[5], &[4, 1], &[2, 1, 2], &[4, 0], &[1, 1, 1, 1, 1]];
    let taken = |sizes: &[usize], options: &Options| match assembled(&in_partition(sizes, options.clone())).0 {
        Ok(_) => true,
        Err(e) => {
            assert_eq!((e.code, e.exit_code), ("NC-E-PARTITION", 78), "{sizes:?}, {options:?}: {e}");
            false
        }
    };
    for sizes in OF_THREE {
        assert!(taken(sizes, &four), "{sizes:?} at version 4");
        assert!(five.iter().all(|options| !taken(sizes, options)), "{sizes:?} at version 5");
    }
    for sizes in OF_FOUR {
        assert!(!taken(sizes, &four), "{sizes:?} at version 4");
        assert!(five.iter().all(|options| taken(sizes, options)), "{sizes:?} at version 5");
    }
    for sizes in misfits {
        assert!([&four, &five[0], &five[1]].iter().all(|options| !taken(sizes, options)), "{sizes:?}");
    }
    assert!([&four, &five[0], &five[1]].iter().all(|options| assembled(options).0.is_ok()), "without a partition");
}

// @spec NC-GYM-CARD-ENGINE-RUN-221
#[test]
fn assemble_refuses_a_version_that_the_manifest_does_not_admit_before_it_calls_the_tick_function() {
    for asked in [0, 1, 2, 3, 6, u32::MAX] {
        // A partition that fits no chain is not what is wrong first.
        for options in [Options { apply_version: Some(asked), ..Options::default() }, in_partition(&[5], Options { apply_version: Some(asked), unchecked_change: true, ..Options::default() })] {
            let (built, calls) = assembled(&options);
            let Err(e) = built else { panic!("{options:?} was assembled") };
            assert_eq!((e.code, e.exit_code, calls), ("CARD-E-VERSION", 64, 0), "{options:?}: {e}");
        }
    }
    // It reads no stream, so the refusals that need one are not its own.
    for options in [Options { apply_version: Some(4), ..Options::default() }, first_part(9_999)] {
        let (built, calls) = assembled(&options);
        assert!(built.is_ok() && calls == 1, "{options:?}");
    }
}

// ---------------------------------------------------------------- version 5 in every partition

// @spec NC-GYM-CARD-ENGINE-RUN-210, NC-GYM-CARD-ENGINE-RUN-144
#[test]
fn a_stream_of_version_5_runs_to_the_same_end_in_every_partition_of_four_operators() {
    let requests = manifest(stream()).world;
    for sizes in OF_FOUR {
        let dir = copy(stream(), "partitions");
        let outcome = run(&dir, &in_partition(sizes, throughout()));
        assert_eq!(outcome.report.stop, StopReason::EndOfStream, "{sizes:?}");
        assert!(left(&dir) == *whole(), "{sizes:?}: another table or another sink");
    }
    // The manifest's own count of approvals, which the generator took from its model of version 5.
    assert_eq!(whole().0.len() as u64 / 128, requests.requests_expected_approved);
    assert_eq!((whole().1.len(), whole().2), (0, 41));
}

// @spec NC-GYM-CARD-ENGINE-RUN-225
#[test]
fn start_refuses_a_partition_that_does_not_split_the_operators_of_the_version_it_applies() {
    let dir = copy(stream(), "misfits");
    let (last, _) = around_the_first_limit();
    let refuses = |sizes: &[usize], options: Options| {
        let (code, exit, detail) = refused(&dir, &in_partition(sizes, options));
        assert_eq!((code, exit), ("NC-E-USAGE", 64), "{sizes:?}: {detail}");
    };
    for sizes in OF_THREE {
        refuses(sizes, throughout());
    }
    for sizes in OF_FOUR {
        refuses(sizes, first_part(last));
    }
    for sizes in [&[5][..], &[4, 0], &[0, 4], &[1, 1, 1, 1, 1], &[]] {
        refuses(sizes, throughout());
        refuses(sizes, first_part(last));
    }
}

// ---------------------------------------------------------------- the changed run

/// Runs the first part up to `epoch` and the rest, with a probe that keeps every image.
fn changed(name: &str, epoch: u64, first: &[usize], second: &[usize]) -> PathBuf {
    let dir = copy(stream(), name);
    let keep = || ProbeOptions { keep_images: Some(EpochSelection::All), ..ProbeOptions::default() };
    let m = manifest(&dir);
    let options = in_partition(first, first_part(epoch));
    let outcome = start(&dir, &options, &Expected::default(), &mut Probe::new(&dir, &m, keep()).unwrap()).unwrap();
    assert_eq!((outcome.report.stop, outcome.report.last_epoch), (StopReason::StopAtEpoch(epoch), epoch));
    let options = in_partition(second, throughout());
    let outcome = start(&dir, &options, &Expected::default(), &mut Probe::new(&dir, &m, keep()).unwrap()).unwrap();
    assert_eq!((outcome.verdict, outcome.resume.resumed, outcome.resume.epoch), (Verdict::Pass, true, epoch));
    // The record after the CHECKPOINT of the stop.
    let checkpoint = records(&dir, "ingress.bin").iter().position(|r| r.status_flag == status::CHECKPOINT && r.sequence_id == epoch).unwrap() as u64;
    assert_eq!(outcome.resume.first_record, checkpoint + 1);
    dir
}

fn kept(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    files(&dir.join("images"))
}

/// Every offered barrier of a stream of forty days, in changing partitions.
// @spec NC-GYM-CARD-ENGINE-RUN-212, NC-GYM-CARD-ENGINE-RUN-213, NC-GYM-CARD-ENGINE-RUN-224
// @spec NC-GYM-CARD-RULES-SWITCH-001, NC-GYM-CARD-RULES-SWITCH-003, NC-GYM-CARD-RULES-SWITCH-004, NC-GYM-CARD-RULES-SWITCH-039
#[test]
fn a_run_that_changes_from_4_to_5_at_any_offered_barrier_leaves_every_byte_of_the_run_of_version_5() {
    let reference = copy(stream(), "all-images");
    let mut probe = Probe::new(&reference, &manifest(&reference), ProbeOptions { keep_images: Some(EpochSelection::All), ..ProbeOptions::default() }).unwrap();
    start(&reference, &throughout(), &Expected::default(), &mut probe).unwrap();
    let images = kept(&reference);
    assert_eq!(images.len(), 41);
    assert!(left(&reference) == *whole());
    let (last, _) = around_the_first_limit();
    for epoch in 1..=last {
        let (first, second) = (OF_THREE[epoch as usize % 4], OF_FOUR[epoch as usize % 8]);
        let dir = changed("every-barrier", epoch, first, second);
        assert!(left(&dir) == *whole(), "changed at epoch {epoch}: another table or another sink");
        let found = kept(&dir);
        assert!(found.keys().eq(images.keys()));
        let other: Vec<&String> = images.iter().filter(|(name, bytes)| found[*name] != **bytes).map(|(name, _)| name).collect();
        assert!(other.is_empty(), "changed at epoch {epoch}: other images at {other:?}");
    }
}

/// Two barriers moved into the middle of the day before, behind requests that no TICK has settled yet.
// @spec NC-GYM-CARD-RULES-SWITCH-005
#[test]
fn a_change_at_a_barrier_that_is_not_clean_leaves_every_byte_of_the_run_of_version_5() {
    let dir = copy(stream(), "unclean");
    let mut all = records(&dir, "ingress.bin");
    let (last, _) = around_the_first_limit();
    for epoch in [5, last] {
        let at = all.iter().position(|r| r.status_flag == status::CHECKPOINT && r.sequence_id == epoch).unwrap();
        let checkpoint = all.remove(at);
        // Behind the last request that is followed by another record of its window.
        let is_request = |r: &WireRecord| r.status_flag == status::NORMAL && r.category_code == 2;
        let to = (1..at).rev().find(|&i| is_request(&all[i - 1]) && all[i].status_flag == status::NORMAL).unwrap();
        all.insert(to, checkpoint);
    }
    put_records(&dir, &all);
    let whole = copy(&dir, "unclean-whole");
    run(&whole, &throughout());
    for epoch in [5, last] {
        let dir = copy(&dir, "unclean-changed");
        run(&dir, &first_part(epoch));
        let accounts = manifest(&dir).params.accounts as usize;
        let slots = left(&dir).3;
        let holds = |auth: &[u8]| u32::from_le_bytes(auth[28..32].try_into().unwrap()) > 0;
        assert!(slots[64..64 * (1 + accounts)].chunks(64).any(holds), "epoch {epoch}: no approval waits for its settlement");
        run(&dir, &throughout());
        assert!(left(&dir) == left(&whole), "changed at epoch {epoch}");
    }
}

/// Records of kind 6 that no version accepts stand before the barrier: a program that asks for the check of the stream to be
/// left out may change there, and the bytes are those of the run of version 5.
// @spec NC-GYM-CARD-RULES-SWITCH-001, NC-GYM-CARD-RULES-SWITCH-003, NC-GYM-CARD-RULES-SWITCH-004
#[test]
fn a_change_behind_refused_limits_alone_leaves_every_byte_of_the_run_of_version_5() {
    let dir = copy(stream(), "refused-limits");
    let mut all = records(&dir, "ingress.bin");
    let limit = *all.iter().find(|r| r.status_flag == status::NORMAL && r.category_code == 6).unwrap();
    let edits: [fn(&mut WireRecord); 4] = [|r| r.primary_value = 0, |r| r.payload[9] = 1, |r| r.domain_id = 0, |r| r.timestamp_ns = 5];
    let third = all.iter().position(|r| r.status_flag == status::CHECKPOINT && r.sequence_id == 3).unwrap();
    for edit in edits {
        let mut record = limit;
        edit(&mut record);
        nc_gym_card::wire::record::seal(&mut record);
        all.insert(third + 1, record);
    }
    put_records(&dir, &all);
    let whole = copy(&dir, "refused-limits-whole");
    run(&whole, &throughout());
    assert_eq!(records(&whole, "dlq.bin").len(), 4);
    refuses_the_version(&dir, &first_part(4), "sets a request limit");
    let dir = copy(&dir, "refused-limits-changed");
    run(&dir, &Options { unchecked_change: true, ..first_part(4) });
    assert_eq!(records(&dir, "dlq.bin").len(), 4);
    run(&dir, &throughout());
    assert!(left(&dir) == left(&whole));
}

/// The table of an early barrier has zero bytes where version 5 keeps its limits, under either version, and the tag of the
/// one manifest.
// @spec NC-GYM-CARD-ENGINE-RUN-213, NC-GYM-CARD-RULES-SWITCH-002
#[test]
fn a_first_part_tags_its_image_for_the_run_of_the_manifest_and_leaves_the_bytes_of_the_limits_alone() {
    let (last, _) = around_the_first_limit();
    let m = manifest(stream());
    let accounts = m.params.accounts as usize;
    for options in [first_part(last), Options { stop_at_epoch: Some(last), ..Options::default() }] {
        let dir = copy(stream(), "tagged");
        run(&dir, &options);
        let slots = left(&dir).3;
        assert_eq!(slots[..8], run_tag(&m).to_le_bytes(), "{options:?}");
        assert!(slots[64..64 * (1 + accounts)].chunks(64).all(|auth| auth[40..48] == [0; 8]), "{options:?}");
        let mut ingress = FileSource::open(&dir.join("ingress.bin")).unwrap();
        assert_eq!(check_images(&mut FsStorage, &dir.join("sp"), &m, &mut ingress).unwrap(), Images::Valid, "{options:?}");
        // The next process has written nothing yet when it stands where the first one stopped.
        let before = files(&dir);
        let e = start(&dir, &Options { stop_at_epoch: Some(last), ..Options::default() }, &Expected::default(), &mut NoWrappers).unwrap_err();
        assert_eq!(e.code, "NC-E-USAGE", "{e}");
        assert_eq!(files(&dir), before);
    }
}

/// Notes the table and the files of the directory when the first TICK is handled, before settlement sees it.
struct Looking {
    dir: PathBuf,
    seen: Arc<Mutex<Option<Seen>>>,
}

type Seen = (Vec<u8>, BTreeMap<String, Vec<u8>>);

struct LookingTick(Settlement, PathBuf, Arc<Mutex<Option<Seen>>>);

impl TickHandler for LookingTick {
    fn on_tick(&mut self, tick_id: u64, timestamp_ns: u64, state: &StateTable) {
        self.2.lock().unwrap().get_or_insert_with(|| (state.as_bytes()[..64 * state.slot_count() as usize].to_vec(), files(&self.1)));
        self.0.on_tick(tick_id, timestamp_ns, state);
    }
}

impl Wrappers for Looking {
    type Source = FileSource;
    type Egress = FileSink;
    type Dlq = FileSink;
    type Storage = FsStorage;
    type Tick = LookingTick;
    fn source(&mut self, inner: FileSource) -> Result<FileSource, NcError> {
        Ok(inner)
    }
    fn egress(&mut self, inner: FileSink) -> Result<FileSink, NcError> {
        Ok(inner)
    }
    fn dlq(&mut self, inner: FileSink) -> Result<FileSink, NcError> {
        Ok(inner)
    }
    fn storage(&mut self, inner: FsStorage) -> Result<FsStorage, NcError> {
        Ok(inner)
    }
    fn tick(&mut self, inner: Settlement) -> Result<LookingTick, NcError> {
        Ok(LookingTick(inner, self.dir.clone(), self.seen.clone()))
    }
}

/// A TICK stands directly behind the barrier, so its handler is the first to see the table of the second part.
// @spec NC-GYM-CARD-RULES-SWITCH-008
#[test]
fn a_second_part_begins_with_every_byte_of_the_table_and_of_the_files_that_the_first_part_left() {
    let (last, _) = around_the_first_limit();
    let base = copy(stream(), "second-part-begins");
    let mut all = records(&base, "ingress.bin");
    let barrier = all.iter().position(|r| r.status_flag == status::CHECKPOINT && r.sequence_id == last).unwrap();
    let tick = *all[barrier..].iter().find(|r| r.status_flag == status::TICK).unwrap();
    all.insert(barrier + 1, tick);
    put_records(&base, &all);
    for (first, second) in [(&[3][..], &[4][..]), (&[1, 1, 1], &[2, 2])] {
        let dir = copy(&base, "second-part");
        run(&dir, &in_partition(first, first_part(last)));
        let (committed, before) = (left(&dir).3, files(&dir));
        assert!(before.contains_key("sp.a") && before.contains_key("sp.b") && committed.iter().any(|b| *b != 0));
        let mut looking = Looking { dir: dir.clone(), seen: Arc::default() };
        let outcome = start(&dir, &in_partition(second, throughout()), &Expected::default(), &mut looking).unwrap();
        assert_eq!((outcome.resume.epoch, outcome.verdict), (last, Verdict::Pass));
        let (table, found) = looking.seen.lock().unwrap().take().expect("a TICK was handled");
        assert!(table == committed, "{second:?}: the table is not the one committed at epoch {last}");
        assert!(found == before, "{second:?}: a file changed before the next record");
    }
}

/// Settlement and the operators of a first part apply version 4: a limit in it is a dead letter of a code that version does
/// not know.
// @spec NC-GYM-CARD-ENGINE-RUN-212, NC-GYM-CARD-ENGINE-RUN-220, NC-GYM-CARD-RULES-SWITCH-043
#[test]
fn a_first_part_past_the_first_limit_runs_when_the_change_is_unchecked_and_dead_letters_the_limit() {
    let (_, after) = around_the_first_limit();
    let dir = copy(stream(), "unchecked");
    run(&dir, &Options { unchecked_change: true, ..first_part(after) });
    let letters = records(&dir, "dlq.bin");
    assert!(!letters.is_empty() && letters.iter().all(|r| r.category_code == 6), "{} dead letters", letters.len());
    // The whole stream as well, without a stop.
    let dir = copy(stream(), "unchecked-whole");
    let outcome = run(&dir, &Options { apply_version: Some(4), unchecked_change: true, ..Options::default() });
    assert_eq!(outcome.report.stop, StopReason::EndOfStream);
    let limits = records(&dir, "ingress.bin").iter().filter(|r| r.status_flag == status::NORMAL && r.category_code == 6).count();
    assert_eq!(records(&dir, "dlq.bin").len(), limits);
    assert!(left(&dir).0.len() > whole().0.len(), "without the limits more requests are approved");
}

// @spec NC-GYM-CARD-RULES-SWITCH-006, NC-GYM-CARD-ENGINE-RUN-224
#[test]
fn a_run_may_change_back_and_forth_as_long_as_the_last_change_comes_before_the_first_limit() {
    let (last, _) = around_the_first_limit();
    let dir = copy(stream(), "back-and-forth");
    run(&dir, &first_part(4));
    run(&dir, &Options { stop_at_epoch: Some(7), ..Options::default() });
    run(&dir, &first_part(last - 1));
    run(&dir, &Options { stop_at_epoch: Some(last), apply_version: Some(5), ..Options::default() });
    run(&dir, &throughout());
    assert!(left(&dir) == *whole());
}

// ---------------------------------------------------------------- the refusals

// @spec NC-GYM-CARD-ENGINE-RUN-216, NC-GYM-CARD-RULES-SWITCH-037
#[test]
fn a_version_that_the_manifest_does_not_admit_is_refused_whatever_else_is_asked() {
    let dir = copy(stream(), "other-version");
    run(&dir, &first_part(3));
    for asked in [0, 1, 2, 3, 6, u32::MAX] {
        for (stop_at_epoch, unchecked_change) in [(None, false), (Some(5), false), (None, true), (Some(5), true)] {
            refuses_the_version(&dir, &Options { apply_version: Some(asked), stop_at_epoch, unchecked_change, ..Options::default() }, "to a stream of rules version 5");
        }
    }
    // A stream of version 4 is run with version 4 and nothing else.
    let mut world = params(true);
    world.set_rules_version(4).unwrap();
    let old = scratch("other-version-of-4");
    std::fs::remove_dir(&old).unwrap();
    generate(&world, &old).unwrap();
    for asked in [1, 3, 5, 6] {
        refuses_the_version(&old, &Options { apply_version: Some(asked), stop_at_epoch: Some(5), ..Options::default() }, "to a stream of rules version 4");
    }
    // The manifest's own version is no change: no stop is wanted, and any is taken.
    for (dir, version) in [(&dir, 5), (&old, 4)] {
        for stop_at_epoch in [Some(9_999), None] {
            check_inputs(dir, &Options { apply_version: Some(version), stop_at_epoch, ..Options::default() }).unwrap();
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-217, NC-GYM-CARD-RULES-SWITCH-009
#[test]
fn version_4_without_an_epoch_to_stop_at_is_refused() {
    let dir = copy(stream(), "no-stop");
    refuses_the_version(&dir, &Options { apply_version: Some(4), ..Options::default() }, "no epoch to stop at");
    run(&dir, &first_part(3));
    refuses_the_version(&dir, &Options { apply_version: Some(4), ..Options::default() }, "no epoch to stop at");
    check_inputs(&dir, &Options { apply_version: Some(4), unchecked_change: true, ..Options::default() }).unwrap();
}

/// The stream with one more CHECKPOINT behind that of epoch 5, which the host refuses, and an END_OF_STREAM behind that of
/// epoch 9, before the rest of the records.
fn with_refused_checkpoints(name: &str) -> PathBuf {
    let dir = copy(stream(), name);
    let mut all = records(&dir, "ingress.bin");
    let fifth = all.iter().position(|r| r.status_flag == status::CHECKPOINT && r.sequence_id == 5).unwrap();
    let mut broken = all[fifth];
    // Its checksum no longer fits.
    broken.sequence_id = 700;
    let ninth = all.iter().position(|r| r.status_flag == status::CHECKPOINT && r.sequence_id == 9).unwrap();
    let end = *all.last().unwrap();
    let tail: Vec<WireRecord> = all.drain(ninth + 1..).collect();
    all.push(end);
    all.extend(tail);
    all.insert(fifth + 1, broken);
    put_records(&dir, &all);
    dir
}

// @spec NC-GYM-CARD-ENGINE-RUN-218, NC-GYM-CARD-RULES-SWITCH-010
#[test]
fn a_stop_that_is_no_barrier_of_the_run_is_refused_whether_or_not_the_change_is_checked() {
    let dir = copy(stream(), "no-barrier");
    let spoilt = with_refused_checkpoints("refused-checkpoints");
    for unchecked_change in [false, true] {
        let stop = |epoch| Options { unchecked_change, ..first_part(epoch) };
        for epoch in [42, 700, u64::MAX] {
            refuses_the_version(&dir, &stop(epoch), &format!("epoch {epoch} is that of no CHECKPOINT the run accepts"));
        }
        // 700 stands in this stream, in a CHECKPOINT with a wrong checksum; 10 and 41 behind the end of the stream.
        for epoch in [700, 10, 41] {
            refuses_the_version(&spoilt, &stop(epoch), &format!("epoch {epoch} is that of no CHECKPOINT the run accepts"));
        }
        for epoch in [1, 5, 9] {
            check_inputs(&spoilt, &stop(epoch)).unwrap();
        }
    }
    assert_eq!(run(&spoilt, &first_part(9)).report.last_epoch, 9);
}

/// The epoch ids of a stream may leave numbers out. A number between two of them is no barrier, also when a CHECKPOINT
/// brings it later, behind a higher one, where the host refuses it.
// @spec NC-GYM-CARD-ENGINE-RUN-218, NC-GYM-CARD-RULES-SWITCH-010
#[test]
fn a_stop_in_a_gap_of_the_epoch_ids_is_refused() {
    let gap = copy(stream(), "gap");
    let mut all = records(&gap, "ingress.bin");
    let of = |all: &[WireRecord], epoch| all.iter().position(|r| r.status_flag == status::CHECKPOINT && r.sequence_id == epoch).unwrap();
    let seventh = of(&all, 7);
    let mut late = all.remove(seventh);
    put_records(&gap, &all);
    let too_late = copy(&gap, "gap-filled-too-late");
    let ninth = of(&all, 9);
    late.timestamp_ns = all[ninth].timestamp_ns;
    nc_gym_card::wire::record::seal(&mut late);
    all.insert(ninth + 1, late);
    put_records(&too_late, &all);
    for dir in [&gap, &too_late] {
        for unchecked_change in [false, true] {
            let stop = |epoch| Options { unchecked_change, ..first_part(epoch) };
            refuses_the_version(dir, &stop(7), "epoch 7 is that of no CHECKPOINT the run accepts");
            for epoch in [6, 8, 10] {
                check_inputs(dir, &stop(epoch)).unwrap();
            }
        }
        assert_eq!(run(dir, &first_part(8)).report.last_epoch, 8);
    }
}

/// The stop and the first limit of the set `limits` stand thousands of records into the stream.
// @spec NC-GYM-CARD-ENGINE-RUN-218, NC-GYM-CARD-ENGINE-RUN-219, NC-GYM-CARD-RULES-SWITCH-010, NC-GYM-CARD-RULES-SWITCH-011
#[test]
fn a_stop_and_a_first_limit_are_found_also_far_into_the_stream() {
    let dir = scratch("far");
    std::fs::remove_dir(&dir).unwrap();
    generate(&WorldParams::limits(), &dir).unwrap();
    let all = records(&dir, "ingress.bin");
    let first = all.iter().position(|r| r.status_flag == status::NORMAL && r.category_code == 6).unwrap();
    let barrier = |r: &WireRecord| (r.status_flag == status::CHECKPOINT).then_some(r.sequence_id);
    let far = all[2_048..first].iter().find_map(barrier).unwrap();
    let (last, after) = (all[..first].iter().rev().find_map(barrier).unwrap(), all[first..].iter().find_map(barrier).unwrap());
    assert!(first > 3 * 2_048 && far < last, "{first}, {far}, {last}");
    for epoch in [far, last] {
        check_inputs(&dir, &first_part(epoch)).unwrap();
    }
    refuses_the_version(&dir, &first_part(after), &format!("record {first} sets a request limit"));
    refuses_the_version(&dir, &first_part(9_999), "epoch 9999 is that of no CHECKPOINT the run accepts");
}

// @spec NC-GYM-CARD-ENGINE-RUN-219, NC-GYM-CARD-RULES-SWITCH-011
#[test]
fn a_stop_behind_a_record_of_kind_6_is_refused_also_when_that_record_is_a_dead_letter() {
    let (last, after) = around_the_first_limit();
    let dir = copy(stream(), "behind-a-limit");
    check_inputs(&dir, &first_part(last)).unwrap();
    for epoch in [after, 41] {
        refuses_the_version(&dir, &first_part(epoch), "sets a request limit");
        check_inputs(&dir, &Options { unchecked_change: true, ..first_part(epoch) }).unwrap();
    }
    // The same record put behind the CHECKPOINT of epoch 2: whole, of no account, and with a wrong checksum.
    let all = records(&dir, "ingress.bin");
    let limit = *all.iter().find(|r| r.status_flag == status::NORMAL && r.category_code == 6).unwrap();
    let second = all.iter().position(|r| r.status_flag == status::CHECKPOINT && r.sequence_id == 2).unwrap();
    let nobody = {
        let mut r = limit;
        r.domain_id = 0;
        nc_gym_card::wire::record::seal(&mut r);
        r
    };
    let broken = {
        let mut r = limit;
        r.primary_value += 1;
        r
    };
    // Only a data record sets a limit.
    let neither = {
        let mut r = limit;
        r.status_flag = status::POISON;
        nc_gym_card::wire::record::seal(&mut r);
        r
    };
    for (what, record, counts) in [("whole", limit, true), ("of no account", nobody, true), ("broken", broken, true), ("poison", neither, false)] {
        let dir = copy(stream(), "early-limit");
        let mut stream = all.clone();
        stream.insert(second + 1, record);
        put_records(&dir, &stream);
        check_inputs(&dir, &first_part(2)).unwrap_or_else(|e| panic!("{what}: {e}"));
        if counts {
            refuses_the_version(&dir, &first_part(3), &format!("record {} sets a request limit", second + 1));
        } else {
            check_inputs(&dir, &first_part(3)).unwrap_or_else(|e| panic!("{what}: {e}"));
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-127, NC-GYM-CARD-RULES-SWITCH-038
#[test]
fn a_barrier_that_the_run_has_passed_is_refused_and_no_file_changes() {
    let dir = copy(stream(), "passed");
    run(&dir, &first_part(6));
    for epoch in [1, 5] {
        for options in [first_part(epoch), Options { unchecked_change: true, ..first_part(epoch) }] {
            let before = files(&dir);
            let e = start(&dir, &options, &Expected::default(), &mut NoWrappers).unwrap_err();
            assert_eq!((e.code, e.exit_code), ("NC-E-USAGE", 64), "{e}");
            assert_eq!(files(&dir), before, "epoch {epoch}");
        }
    }
}

/// A run parameter of a manifest of version 5 outside the rules, one at a time, whichever version is to be applied.
// @spec NC-GYM-CARD-ENGINE-RUN-037, NC-GYM-CARD-ENGINE-RUN-136
#[test]
fn a_run_of_version_5_with_a_parameter_outside_the_rules_is_refused_and_changes_no_file() {
    let rows = [
        ("accounts", "0"),
        ("start_date", "1970-01-01"),
        ("end_date", "2027-12-31"),
        ("approvals_per_account", "65536"),
        ("issuers", "0"),
        ("late_fee_first", "65536"),
        ("late_fee_repeat", "65536"),
        ("hold_days", "0"),
        ("hold_days", "3661"),
    ];
    let good = std::fs::read_to_string(stream().join("ingress.manifest")).unwrap();
    for (key, value) in rows {
        let dir = copy(stream(), "outside-the-rules");
        let line = |l: &str| if l.starts_with(&format!("{key} = ")) { format!("{key} = {value}\n") } else { format!("{l}\n") };
        let body: String = good.lines().filter(|l| !l.starts_with("identity = ")).map(line).collect();
        let identity: String = Sha256::digest(&body).iter().map(|b| format!("{b:02x}")).collect();
        std::fs::write(dir.join("ingress.manifest"), format!("{body}identity = {identity}\n")).unwrap();
        for options in [throughout(), first_part(1)] {
            let (code, exit, detail) = refused(&dir, &options);
            assert_eq!((code, exit), ("CARD-E-MANIFEST", 65), "{key} = {value}: {detail}");
            assert!(!detail.contains("identity"), "{key} = {value}: {detail}");
        }
    }
}

/// The checks of the version in their places among the others.
// @spec NC-GYM-CARD-ENGINE-RUN-045, NC-GYM-CARD-ENGINE-RUN-136
#[test]
fn of_several_faults_the_first_in_the_order_of_the_steps_is_named() {
    let (_, after) = around_the_first_limit();
    let dir = copy(stream(), "order");
    let other_version = Options { apply_version: Some(3), ..Options::default() };
    let behind_a_limit = first_part(after);
    // Options, then the manifest, then the version, then the partition, then the stream, then what the stream allows.
    assert_eq!(refused(&dir, &Options { stop_at_epoch: Some(0), ..other_version.clone() }).0, "NC-E-USAGE");
    assert_eq!(refused(&dir, &in_partition(&[2, 2], other_version.clone())).0, "CARD-E-VERSION");
    assert_eq!(refused(&dir, &in_partition(&[2, 2], Options { stop_at_epoch: None, ..first_part(1) })).0, "CARD-E-VERSION");
    assert_eq!(refused(&dir, &in_partition(&[2, 2], behind_a_limit.clone())).0, "NC-E-USAGE");
    let mut bytes = std::fs::read(dir.join("ingress.bin")).unwrap();
    bytes[700] ^= 1;
    std::fs::write(dir.join("ingress.bin"), &bytes).unwrap();
    assert_eq!(refused(&dir, &other_version).0, "CARD-E-VERSION");
    assert_eq!(refused(&dir, &in_partition(&[2, 2], behind_a_limit.clone())).0, "NC-E-USAGE");
    assert_eq!(refused(&dir, &behind_a_limit).0, "CARD-E-INGRESS-MISMATCH");
    // The end of the stream before what the stream allows, and that before the kinds of the written files.
    let mut all = records(stream(), "ingress.bin");
    let end = all.pop().unwrap();
    put_records(&dir, &all);
    assert_eq!(refused(&dir, &behind_a_limit).0, "CARD-E-STREAM-END");
    all.push(end);
    put_records(&dir, &all);
    std::fs::write(dir.join("sp.a"), b"no image").unwrap();
    std::fs::hard_link(dir.join("sp.a"), dir.join("second-name")).unwrap();
    assert_eq!(refused(&dir, &behind_a_limit).0, "CARD-E-VERSION");
    let e = start(&dir, &first_part(1), &Expected::default(), &mut NoWrappers).unwrap_err();
    assert_eq!(e.code, "CARD-E-FILE-KIND", "{e}");
    let text = std::fs::read_to_string(dir.join("ingress.manifest")).unwrap();
    std::fs::write(dir.join("ingress.manifest"), text.replace("accounts = 10\n", "accounts = 11\n")).unwrap();
    assert_eq!(refused(&dir, &other_version).0, "CARD-E-MANIFEST");
}

// ---------------------------------------------------------------- a run that stands at its stop

// @spec NC-GYM-CARD-ENGINE-RUN-222, NC-GYM-CARD-ENGINE-RUN-223
#[test]
fn stands_at_stop_answers_yes_at_the_newest_image_alone_and_changes_nothing() {
    let dir = copy(stream(), "stands");
    assert!(!stands_at_stop(&dir, &first_part(6)).unwrap(), "no image yet");
    assert!(!stands_at_stop(&dir, &throughout()).unwrap(), "no image and no stop");
    assert!(dir.join("lock").exists());
    run(&dir, &first_part(6));
    let before = files(&dir);
    for (options, stands) in [
        (first_part(6), true),
        (Options { stop_at_epoch: Some(6), ..Options::default() }, true),
        (Options { unchecked_change: true, ..first_part(6) }, true),
        // The other image of the pair, and barriers on either side.
        (first_part(5), false),
        (first_part(4), false),
        (first_part(7), false),
        (throughout(), false),
        (Options { stop_at_epoch: Some(9_999), ..Options::default() }, false),
    ] {
        assert_eq!(stands_at_stop(&dir, &options).unwrap(), stands, "{options:?}");
        assert_eq!(files(&dir), before, "{options:?}");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-223
#[test]
fn stands_at_stop_gives_the_error_of_start_for_each_of_the_steps_1_to_8() {
    type Prepare = fn(&Path);
    let made = copy(stream(), "steps-made");
    run(&made, &first_part(6));
    let rows: [(&str, Prepare, Options, &str); 9] = [
        ("options", |_| (), in_partition(&[1], first_part(6)), "NC-E-USAGE"),
        ("no manifest", |d| std::fs::remove_file(d.join("ingress.manifest")).unwrap(), first_part(6), "NC-E-INPUT-MISSING"),
        ("version", |_| (), Options { apply_version: Some(3), ..first_part(6) }, "CARD-E-VERSION"),
        ("partition", |_| (), in_partition(&[2, 2], first_part(6)), "NC-E-USAGE"),
        ("no barrier", |_| (), first_part(700), "CARD-E-VERSION"),
        ("kind", |d| std::fs::hard_link(d.join("egress.bin"), d.join("second-name")).unwrap(), first_part(6), "CARD-E-FILE-KIND"),
        ("foreign", |d| put_records(d, &records(d, "ingress.bin")[..].iter().map(|r| {
            let mut r = *r;
            if r.status_flag == status::END_OF_STREAM {
                r.timestamp_ns += 1;
                nc_gym_card::wire::record::seal(&mut r);
            }
            r
        }).collect::<Vec<_>>()), first_part(6), "CARD-E-IMAGE-FOREIGN"),
        ("no sink", |d| std::fs::remove_file(d.join("dlq.bin")).unwrap(), first_part(6), "CARD-E-SINK-MISSING"),
        ("no stop", |_| (), Options { stop_at_epoch: None, ..first_part(6) }, "CARD-E-VERSION"),
    ];
    for (what, prepare, options, code) in rows {
        let dir = copy(&made, "steps");
        prepare(&dir);
        let before = files(&dir);
        let asked = stands_at_stop(&dir, &options).unwrap_err();
        let started = start(&dir, &options, &Expected::default(), &mut NoWrappers).unwrap_err();
        assert_eq!((asked.code, asked.exit_code, &asked.detail), (started.code, started.exit_code, &started.detail), "{what}");
        assert_eq!(asked.code, code, "{what}: {asked}");
        assert_eq!(files(&dir), before, "{what}");
    }
    let held = nc_gym_card::run::lock_dir(&made).unwrap();
    assert_eq!(stands_at_stop(&made, &first_part(6)).unwrap_err().code, "CARD-E-LOCKED");
    drop(held);
    assert_eq!(stands_at_stop(&made.join("nowhere"), &first_part(6)).unwrap_err().code, "NC-E-INPUT-MISSING");
}
