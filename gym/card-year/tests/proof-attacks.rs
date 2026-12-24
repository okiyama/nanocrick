// lane: proof-attacks
//! The engine attacks N1 to N13 (`proof-design.md` §10).
//!
//! The cases run here with the suite's own sides, but for the probe around `assemble`, which has a small stand-in in
//! [`StandIn`]; the tests that need the probe itself or a life wait for its lane. The tests with [`Tampered`] show
//! that each assertion can fail, and those of `prepared` read from the files what a case did to its directory.

use nanocrick::abi::{status, NC_RECFLAG_CRC_PRESENT};
use nanocrick::savepoint::{self, validate_bytes, CommitHeader, FsStorage, OpenMode, Storage};
use nanocrick::{FileSink, FileSource, NcError, RunReport, SavepointHeader, StateTable, StopReason, WireRecord};
use nc_gym_card::proof::args::WorldChoice;
use nc_gym_card::proof::compare::payments::{payment_cases, EdgeStream};
use nc_gym_card::proof::compare::SinkName;
use nc_gym_card::proof::engine_attacks::cases::{self, CASES};
use nc_gym_card::proof::engine_attacks::edit::{self, Crc, Edited, Place, FORGED_EPOCH};
use nc_gym_card::proof::engine_attacks::judge::{dangling, halves, missing, report, CaseEnd, Check, Side, ASSERTIONS};
use nc_gym_card::proof::engine_attacks::pair::{self, judge_raw, judge_refused, killed_later, right, rounds, Overlap, Pairing, Refused, Round, Rounds};
use nc_gym_card::proof::engine_attacks::payments;
use nc_gym_card::proof::engine_attacks::sides::{changed, life_args, raw_run, run_args, snapshot, CardYear, GuardedEnd, RawEnd, Sides, Snapshot};
use nc_gym_card::proof::evidence::ENGINE_BREAKS;
use nc_gym_card::proof::epochs::{EpochLine, Epochs, EpochsWriter, Mark};
use nc_gym_card::proof::fixtures::{fixture, Fixture};
use nc_gym_card::proof::image::Image;
use nc_gym_card::proof::life::{Evidence, Phase};
use nc_gym_card::proof::predict::{self, Prediction};
use nc_gym_card::proof::{rundir, ProofError, Scale, SuiteContext};
use nc_gym_card::run::{self, files, NoWrappers, Options, Wrappers};
use nc_gym_card::settle::Settlement;
use nc_gym_card::wire::record::{checkpoint, end_of_stream, from_bytes, is_sealed, to_bytes};
use nc_gym_card::wire::{self, LedgerSlot, PaymentPayload, RecordKind, StatementSlot, DAY_NS, SECOND_NS};
use nc_gym_card::world::{generate, Derivation, Manifest};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};

const EXE: &str = env!("CARGO_BIN_EXE_card-year");

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("proof-attacks-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn records(bytes: &[u8]) -> Vec<WireRecord> {
    bytes.chunks_exact(128).map(|r| from_bytes(r.try_into().unwrap())).collect()
}

fn bytes(records: &[WireRecord]) -> Vec<u8> {
    records.iter().flat_map(|r| *to_bytes(r)).collect()
}

/// The stream `short`, its manifest and the oracle's answer to it, made once.
fn short() -> &'static (Vec<u8>, Manifest, Prediction) {
    static SHORT: OnceLock<(Vec<u8>, Manifest, Prediction)> = OnceLock::new();
    SHORT.get_or_init(|| {
        let dir = scratch("short");
        let manifest = generate(&fixture("short").unwrap().params, &dir).unwrap();
        let ingress = dir.join(files::INGRESS);
        let prediction = predict::predict(&mut predict::model(&manifest).unwrap(), &ingress).unwrap();
        (std::fs::read(ingress).unwrap(), manifest, prediction)
    })
}

/// Positions of the records with a status.
fn positions(records: &[WireRecord], status_flag: u8) -> Vec<usize> {
    records.iter().enumerate().filter(|(_, r)| r.status_flag == status_flag).map(|(i, _)| i).collect()
}

// ---- The suite's own sides, but for the probe ---------------------------------------------------

/// Why a run was made, and the directory as it found it.
struct Entered {
    raw: bool,
    fresh: bool,
    files: Snapshot,
}

/// [`CardYear`] with a small recorder in the place of the probe around `assemble`. It also notes what the case
/// asked for and what each run found in its directory.
struct StandIn {
    inner: CardYear,
    /// The fixtures asked for.
    streams: Vec<Fixture>,
    /// The labels of the altered streams described.
    labels: Vec<String>,
    /// The first stream made.
    base: Snapshot,
    /// What the last `run_to` left.
    committed: Rc<RefCell<Snapshot>>,
    entered: Vec<Entered>,
}

impl Default for StandIn {
    fn default() -> StandIn {
        StandIn { inner: CardYear { binary: EXE.into() }, streams: vec![], labels: vec![], base: Snapshot::new(), committed: Rc::default(), entered: vec![] }
    }
}

/// Keeps the image and the `epoch` line of every commit, as the probe does: an epoch is committed when its image is valid.
struct Recorder {
    dir: PathBuf,
}

struct RecordingStorage {
    inner: FsStorage,
    dir: PathBuf,
    seen: BTreeSet<u64>,
    epochs: EpochsWriter,
}

fn valid_images(dir: &Path) -> Vec<(Vec<u8>, SavepointHeader)> {
    let read = |name| {
        let file = std::fs::read(dir.join(name)).ok()?;
        let header = validate_bytes(&file).ok()?;
        Some((file, header))
    };
    [files::IMAGE_A, files::IMAGE_B].into_iter().filter_map(read).collect()
}

impl RecordingStorage {
    fn note(&mut self) {
        for (file, header) in valid_images(&self.dir) {
            if self.seen.insert(header.epoch_id) {
                std::fs::create_dir_all(self.dir.join(rundir::IMAGES)).unwrap();
                std::fs::write(rundir::image_path(&self.dir, header.epoch_id), file).unwrap();
                self.epochs.epoch(&EpochLine::from_header(Mark::Closed, 1, &header)).unwrap();
            }
        }
    }
}

impl Storage for RecordingStorage {
    type File = std::fs::File;
    fn open(&mut self, path: &Path, mode: OpenMode) -> std::io::Result<Self::File> {
        self.inner.open(path, mode)
    }
    fn exists(&mut self, path: &Path) -> std::io::Result<bool> {
        self.inner.exists(path)
    }
    fn len(&mut self, f: &mut Self::File) -> std::io::Result<u64> {
        self.inner.len(f)
    }
    fn set_len(&mut self, f: &mut Self::File, len: u64) -> std::io::Result<()> {
        self.inner.set_len(f, len)
    }
    fn write_at(&mut self, f: &mut Self::File, offset: u64, buf: &[u8]) -> std::io::Result<()> {
        self.inner.write_at(f, offset, buf)
    }
    fn read_at(&mut self, f: &mut Self::File, offset: u64, buf: &mut [u8]) -> std::io::Result<()> {
        self.inner.read_at(f, offset, buf)
    }
    fn sync_data(&mut self, f: &mut Self::File) -> std::io::Result<()> {
        self.inner.sync_data(f)?;
        self.note();
        Ok(())
    }
    fn rename(&mut self, from: &Path, to: &Path) -> std::io::Result<()> {
        self.inner.rename(from, to)?;
        self.note();
        Ok(())
    }
    fn sync_dir(&mut self, dir: &Path) -> std::io::Result<()> {
        self.inner.sync_dir(dir)
    }
    fn remove(&mut self, path: &Path) -> std::io::Result<()> {
        self.inner.remove(path)
    }
}

impl Wrappers for Recorder {
    type Source = FileSource;
    type Egress = FileSink;
    type Dlq = FileSink;
    type Storage = RecordingStorage;
    type Tick = Settlement;
    fn source(&mut self, inner: FileSource) -> Result<FileSource, NcError> {
        Ok(inner)
    }
    fn egress(&mut self, inner: FileSink) -> Result<FileSink, NcError> {
        Ok(inner)
    }
    fn dlq(&mut self, inner: FileSink) -> Result<FileSink, NcError> {
        Ok(inner)
    }
    fn storage(&mut self, inner: FsStorage) -> Result<RecordingStorage, NcError> {
        let seen = valid_images(&self.dir).iter().map(|(_, h)| h.epoch_id).collect();
        Ok(RecordingStorage { inner, dir: self.dir.clone(), seen, epochs: EpochsWriter::open(&self.dir).unwrap() })
    }
    fn tick(&mut self, inner: Settlement) -> Result<Settlement, NcError> {
        Ok(inner)
    }
}

impl Sides for StandIn {
    fn stream(&mut self, wanted: &Fixture, dir: &Path) -> Result<Manifest, ProofError> {
        self.streams.push(wanted.clone());
        let manifest = self.inner.stream(wanted, dir)?;
        if self.base.is_empty() {
            self.base = snapshot(dir)?;
        }
        Ok(manifest)
    }
    fn describe(&mut self, base: &Manifest, dir: &Path, label: &str) -> Result<Manifest, ProofError> {
        self.labels.push(label.into());
        self.inner.describe(base, dir, label)
    }
    fn run_to(&mut self, dir: &Path, epoch: u64) -> Result<(), ProofError> {
        self.inner.run_to(dir, epoch)?;
        *self.committed.borrow_mut() = snapshot(dir)?;
        Ok(())
    }
    fn whole(&mut self, dir: &Path) -> Result<(), ProofError> {
        self.inner.whole(dir)
    }
    fn raw(&mut self, dir: &Path) -> RawEnd {
        self.entered.push(Entered { raw: true, fresh: false, files: snapshot(dir).unwrap() });
        let manifest = Manifest::read(&dir.join(files::MANIFEST)).unwrap();
        raw_run(dir, &manifest, &Options::default(), &mut Recorder { dir: dir.into() })
    }
    fn guarded(&mut self, dir: &Path, fresh: bool) -> GuardedEnd {
        self.entered.push(Entered { raw: false, fresh, files: snapshot(dir).unwrap() });
        self.inner.guarded(dir, fresh)
    }
    fn digest(&mut self, dir: &Path) -> Result<[u8; 32], ProofError> {
        self.inner.digest(dir)
    }
    fn compare(&mut self, dir: &Path) -> Result<Option<(SinkName, u64)>, ProofError> {
        self.inner.compare(dir)
    }
    fn oracle(&mut self, dir: &Path, manifest: &Manifest, ingress: &[u8], after: u64) -> Result<Option<String>, ProofError> {
        self.inner.oracle(dir, manifest, ingress, after)
    }
}

type Hook<T> = Option<Box<dyn FnMut(&Path, T) -> T>>;

/// [`StandIn`] with some answers replaced: an engine without the break, or a guard that does not guard.
#[derive(Default)]
struct Tampered {
    inner: StandIn,
    /// Instead of the raw run.
    raw: Option<fn(&Path) -> RawEnd>,
    /// After the raw run.
    after_raw: Hook<RawEnd>,
    /// Instead of the guarded run.
    guarded: Option<fn(&Path) -> GuardedEnd>,
    /// After the guarded run.
    after_guarded: Hook<GuardedEnd>,
    digest: Hook<[u8; 32]>,
    compare: Option<fn(Option<(SinkName, u64)>) -> Option<(SinkName, u64)>>,
    oracle: Option<&'static str>,
}

impl Sides for Tampered {
    fn stream(&mut self, fixture: &Fixture, dir: &Path) -> Result<Manifest, ProofError> {
        self.inner.stream(fixture, dir)
    }
    fn describe(&mut self, base: &Manifest, dir: &Path, label: &str) -> Result<Manifest, ProofError> {
        self.inner.describe(base, dir, label)
    }
    fn run_to(&mut self, dir: &Path, epoch: u64) -> Result<(), ProofError> {
        self.inner.run_to(dir, epoch)
    }
    fn whole(&mut self, dir: &Path) -> Result<(), ProofError> {
        self.inner.whole(dir)
    }
    fn raw(&mut self, dir: &Path) -> RawEnd {
        let end = self.raw.map_or_else(|| self.inner.raw(dir), |raw| raw(dir));
        match &mut self.after_raw {
            Some(after) => after(dir, end),
            None => end,
        }
    }
    fn guarded(&mut self, dir: &Path, fresh: bool) -> GuardedEnd {
        let end = self.guarded.map_or_else(|| self.inner.guarded(dir, fresh), |guarded| guarded(dir));
        match &mut self.after_guarded {
            Some(after) => after(dir, end),
            None => end,
        }
    }
    fn digest(&mut self, dir: &Path) -> Result<[u8; 32], ProofError> {
        let digest = self.inner.digest(dir)?;
        Ok(match &mut self.digest {
            Some(replace) => replace(dir, digest),
            None => digest,
        })
    }
    fn compare(&mut self, dir: &Path) -> Result<Option<(SinkName, u64)>, ProofError> {
        let named = self.inner.compare(dir)?;
        Ok(self.compare.map_or(named, |wrong| wrong(named)))
    }
    fn oracle(&mut self, dir: &Path, manifest: &Manifest, ingress: &[u8], after: u64) -> Result<Option<String>, ProofError> {
        self.oracle.map_or_else(|| self.inner.oracle(dir, manifest, ingress, after), |why| Ok(Some(why.into())))
    }
}

/// Runs a case with these sides.
fn attack(test: &str, id: &str, sides: &mut dyn Sides) -> Vec<Check> {
    cases::run(id, sides, &scratch(&format!("{test}-{id}"))).unwrap_or_else(|e| panic!("{id}: {e}"))
}

fn count(checks: &[Check]) -> BTreeMap<&'static str, u64> {
    let mut counts = BTreeMap::new();
    for check in checks {
        *counts.entry(check.assertion).or_default() += 1;
    }
    counts
}

/// The case evaluates exactly these assertions, once each, and they hold.
fn holds(id: &str, specs: &[&str]) {
    let checks = attack("holds", id, &mut StandIn::default());
    assert_eq!(count(&checks), specs.iter().map(|s| (*s, 1)).collect(), "{id}");
    for check in &checks {
        assert!(check.holds, "{id} {}: {}", check.assertion, check.detail);
        assert_eq!(check.case, id);
    }
}

/// With these sides the named assertions of the case are evaluated and fail.
fn fails(test: &str, id: &str, specs: &[&str], sides: &mut dyn Sides) -> Vec<Check> {
    let checks = attack(test, id, sides);
    for spec in specs {
        let of_spec: Vec<&Check> = checks.iter().filter(|c| c.assertion == *spec).collect();
        assert!(!of_spec.is_empty(), "{test}: {id} skipped {spec}");
        assert!(of_spec.iter().all(|c| !c.holds && !c.detail.is_empty()), "{test}: {id} passes {spec}: {of_spec:?}");
    }
    checks
}

// ---- The attacks, against the engine and `start` ------------------------------------------------

// @spec NC-GYM-CARD-PROOF-304, NC-GYM-CARD-PROOF-305, NC-GYM-CARD-PROOF-497
#[test]
fn n1_a_savepoint_goes_on_over_a_stream_with_other_amounts_in_the_bare_engine_and_is_refused_by_start() {
    holds("n1", &["PROOF-304", "PROOF-305", "PROOF-497"]);
}

// @spec NC-GYM-CARD-PROOF-306, NC-GYM-CARD-PROOF-308, NC-GYM-CARD-PROOF-498
#[test]
fn n2_a_flipped_bit_in_a_committed_sink_stays_and_only_the_digest_and_compare_show_it() {
    holds("n2-flip-egress", &["PROOF-306", "PROOF-308", "PROOF-498"]);
    holds("n2-flip-dlq", &["PROOF-306", "PROOF-308", "PROOF-498"]);
}

// @spec NC-GYM-CARD-PROOF-307, NC-GYM-CARD-PROOF-308, NC-GYM-CARD-PROOF-498
#[test]
fn n2_zeros_in_place_of_a_committed_sink_stay_and_only_the_digest_and_compare_show_them() {
    holds("n2-zero-egress", &["PROOF-307", "PROOF-308", "PROOF-498"]);
    holds("n2-zero-dlq", &["PROOF-307", "PROOF-308", "PROOF-498"]);
}

// @spec NC-GYM-CARD-PROOF-309, NC-GYM-CARD-PROOF-312, NC-GYM-CARD-PROOF-330
#[test]
fn n3_a_forged_epoch_with_a_stale_crc_is_a_dead_letter_and_the_guarded_run_fails() {
    holds("n3-middle-stale", &["PROOF-309", "PROOF-312", "PROOF-330"]);
}

// @spec NC-GYM-CARD-PROOF-310, NC-GYM-CARD-PROOF-311, NC-GYM-CARD-PROOF-312, NC-GYM-CARD-PROOF-330
#[test]
fn n3_an_accepted_epoch_of_2_to_the_63_stops_every_later_commit_and_the_guarded_run_fails() {
    for id in ["n3-middle-resealed", "n3-middle-cleared"] {
        holds(id, &["PROOF-310", "PROOF-311", "PROOF-312", "PROOF-330"]);
    }
}

// @spec NC-GYM-CARD-PROOF-311, NC-GYM-CARD-PROOF-313, NC-GYM-CARD-PROOF-330, NC-GYM-CARD-PROOF-499, NC-GYM-CARD-PROOF-500
#[test]
fn n3_a_forged_epoch_in_the_last_checkpoint_ends_the_raw_run_with_success_and_fails_the_guarded_one() {
    holds("n3-last-stale", &["PROOF-313", "PROOF-330", "PROOF-499"]);
    for id in ["n3-last-resealed", "n3-last-cleared"] {
        holds(id, &["PROOF-311", "PROOF-313", "PROOF-330", "PROOF-500"]);
    }
}

// @spec NC-GYM-CARD-PROOF-314, NC-GYM-CARD-PROOF-315
#[test]
fn n4_without_both_images_the_bare_engine_starts_over_and_the_guarded_run_refuses() {
    holds("n4-whole", &["PROOF-314", "PROOF-315"]);
}

// @spec NC-GYM-CARD-PROOF-316, NC-GYM-CARD-PROOF-317
#[test]
fn n4_without_both_images_and_the_consumed_ingress_the_bare_engine_loses_committed_egress() {
    holds("n4-trimmed", &["PROOF-316", "PROOF-317"]);
}

// @spec NC-GYM-CARD-PROOF-318, NC-GYM-CARD-PROOF-501
#[test]
fn n5_with_either_image_deleted_both_runs_resume_from_the_other() {
    holds("n5-older", &["PROOF-318", "PROOF-501"]);
    holds("n5-newer", &["PROOF-318", "PROOF-501"]);
}

// @spec NC-GYM-CARD-PROOF-319, NC-GYM-CARD-PROOF-320
#[test]
fn n6_a_savepoint_over_a_stream_with_other_approvals_per_account_is_refused_by_both() {
    holds("n6", &["PROOF-319", "PROOF-320"]);
}

// @spec NC-GYM-CARD-PROOF-321, NC-GYM-CARD-PROOF-502
#[test]
fn n7_a_sink_cut_below_its_committed_length_is_refused_by_both_with_the_sinks_unchanged() {
    holds("n7-egress", &["PROOF-321", "PROOF-502"]);
    holds("n7-dlq", &["PROOF-321", "PROOF-502"]);
}

// @spec NC-GYM-CARD-PROOF-322, NC-GYM-CARD-PROOF-323, NC-GYM-CARD-PROOF-330
#[test]
fn n8_without_the_final_checkpoint_the_raw_egress_runs_ahead_of_the_export_and_start_refuses() {
    holds("n8-no-final-checkpoint", &["PROOF-322", "PROOF-323", "PROOF-330"]);
}

// @spec NC-GYM-CARD-PROOF-324, NC-GYM-CARD-PROOF-325, NC-GYM-CARD-PROOF-330
#[test]
fn n8_an_ingress_cut_inside_its_last_record_fails_the_raw_run_at_its_end_and_start_refuses() {
    holds("n8-cut", &["PROOF-324", "PROOF-325", "PROOF-330"]);
}

// @spec NC-GYM-CARD-PROOF-326, NC-GYM-CARD-PROOF-330, NC-GYM-CARD-PROOF-503
#[test]
fn n9_an_authorization_leg_without_its_crc_is_a_dead_letter_with_reason_11_in_both_runs() {
    holds("n9-amount", &["PROOF-326", "PROOF-330", "PROOF-503"]);
}

// @spec NC-GYM-CARD-PROOF-327, NC-GYM-CARD-PROOF-330, NC-GYM-CARD-PROOF-504
#[test]
fn n9_a_tick_that_goes_back_without_its_crc_is_ignored_and_counted_in_both_runs() {
    holds("n9-tick", &["PROOF-327", "PROOF-330", "PROOF-504"]);
}

// @spec NC-GYM-CARD-PROOF-328, NC-GYM-CARD-PROOF-329, NC-GYM-CARD-PROOF-330
#[test]
fn n10_an_end_of_stream_in_the_middle_ends_the_raw_run_with_success_and_fails_the_guarded_one() {
    holds("n10", &["PROOF-328", "PROOF-329", "PROOF-330"]);
}

// @spec NC-GYM-CARD-PROOF-339, NC-GYM-CARD-PROOF-340, NC-GYM-CARD-PROOF-341
#[test]
fn n12_an_untagged_image_is_resumed_by_the_bare_engine_refused_by_start_and_run_fresh_starts_over() {
    holds("n12", &["PROOF-339", "PROOF-340", "PROOF-341"]);
}

// @spec NC-GYM-CARD-PROOF-651, NC-GYM-CARD-PROOF-653
#[test]
fn n13_an_image_of_epoch_0_is_resumed_by_the_bare_engine_to_the_right_outputs_and_refused_by_start() {
    holds("n13-epoch", &["PROOF-651", "PROOF-653"]);
}

// @spec NC-GYM-CARD-PROOF-652, NC-GYM-CARD-PROOF-653
#[test]
fn n13_an_image_of_epoch_0_with_a_moved_offset_is_resumed_by_the_bare_engine_and_refused_by_start() {
    holds("n13-moved", &["PROOF-652", "PROOF-653"]);
}

/// The first record from `cursor` on that a sound run of `short` writes to egress: its position.
fn next_approved(cursor: u64) -> u64 {
    let (base, _, prediction) = short();
    let position = *prediction.egress.iter().find(|p| **p >= cursor).expect("an approval after the cursor");
    assert_eq!(records(base)[position as usize].category_code, RecordKind::AuthDecide as u16);
    position
}

// Of the requests of `short` from 653 to 675 only those at 655, 661 and 675 are approved.
// @spec NC-GYM-CARD-PROOF-652
#[test]
fn the_moved_offset_of_n13_stands_after_the_next_approval_and_passes_over_declined_requests() {
    let (base, _, prediction) = short();
    let kind = |p: u64| records(base)[p as usize].category_code;
    for declined in [653, 657, 659, 663, 667, 669, 671] {
        assert!(kind(declined) == RecordKind::AuthDecide as u16 && !prediction.egress.contains(&declined), "{declined}");
    }
    // One declined request is passed over from 653 on, and four from 663 on.
    for (from, offset) in [(653, 656), (663, 676)] {
        assert_eq!(edit::after_next_approval(&prediction.egress, from), Some(offset));
        assert_eq!(next_approved(from) + 1, offset);
    }
    // An approval at the cursor itself is the next one, and after the last there is none.
    assert_eq!(edit::after_next_approval(&[3, 8], 3), Some(4));
    assert_eq!(edit::after_next_approval(&[3, 8], 4), Some(9));
    assert_eq!(edit::after_next_approval(&[3, 8], 9), None);
}

// Read from the files the raw half left, not from the verdict of the case.
// @spec NC-GYM-CARD-PROOF-652
#[test]
fn n13_the_approval_a_moved_offset_jumps_over_is_in_the_egress_of_a_sound_run_and_not_in_that_of_the_raw_one() {
    let mut sides = StandIn::default();
    attack("n13-files", "n13-moved", &mut sides);
    let (cursor, committed, _) = offsets(&sides.committed.borrow());
    let (base, manifest, _) = short();
    let jumped = records(base)[next_approved(cursor) as usize];
    let raw = std::fs::read(Path::new(env!("CARGO_TARGET_TMPDIR")).join("proof-attacks-n13-files-n13-moved/raw").join(files::EGRESS)).unwrap();
    let sound = undisturbed_egress("n13-sound", manifest, base);
    // Egress holds the record it approves with another status and CRC.
    let copies = |egress: &[u8]| records(egress).iter().filter(|r| (r.sequence_id, r.timestamp_ns, r.domain_id) == (jumped.sequence_id, jumped.timestamp_ns, jumped.domain_id)).count();
    assert_eq!((copies(&sound), copies(&raw)), (1, 0));
    let committed = committed as usize * 128;
    assert!(committed > 0 && raw.len() > committed && raw[..committed] == sound[..committed], "the committed part stays and the run goes on after it");
}

// ---- Each assertion can fail --------------------------------------------------------------------

/// Every case in one process with its raw and its guarded assertions.
const HALVES: [(&str, &[&str], &[&str]); 31] = [
    ("n1", &["PROOF-305", "PROOF-497"], &["PROOF-304"]),
    ("n2-flip-egress", &["PROOF-498"], &["PROOF-306", "PROOF-308"]),
    ("n2-flip-dlq", &["PROOF-498"], &["PROOF-306", "PROOF-308"]),
    ("n2-zero-egress", &["PROOF-498"], &["PROOF-307", "PROOF-308"]),
    ("n2-zero-dlq", &["PROOF-498"], &["PROOF-307", "PROOF-308"]),
    ("n3-middle-stale", &["PROOF-309", "PROOF-330"], &["PROOF-312"]),
    ("n3-middle-resealed", &["PROOF-310", "PROOF-311", "PROOF-330"], &["PROOF-312"]),
    ("n3-middle-cleared", &["PROOF-310", "PROOF-311", "PROOF-330"], &["PROOF-312"]),
    ("n3-last-stale", &["PROOF-499", "PROOF-330"], &["PROOF-313"]),
    ("n3-last-resealed", &["PROOF-500", "PROOF-311", "PROOF-330"], &["PROOF-313"]),
    ("n3-last-cleared", &["PROOF-500", "PROOF-311", "PROOF-330"], &["PROOF-313"]),
    ("n4-whole", &["PROOF-315"], &["PROOF-314"]),
    ("n4-trimmed", &["PROOF-317"], &["PROOF-316"]),
    ("n5-older", &["PROOF-501"], &["PROOF-318"]),
    ("n5-newer", &["PROOF-501"], &["PROOF-318"]),
    ("n6", &["PROOF-320"], &["PROOF-319"]),
    ("n7-egress", &["PROOF-502"], &["PROOF-321"]),
    ("n7-dlq", &["PROOF-502"], &["PROOF-321"]),
    ("n8-no-final-checkpoint", &["PROOF-323", "PROOF-330"], &["PROOF-322"]),
    ("n8-cut", &["PROOF-325", "PROOF-330"], &["PROOF-324"]),
    ("n9-amount", &["PROOF-326", "PROOF-330"], &["PROOF-503"]),
    ("n9-tick", &["PROOF-327", "PROOF-330"], &["PROOF-504"]),
    ("n10", &["PROOF-328", "PROOF-330"], &["PROOF-329"]),
    ("n13-epoch", &["PROOF-651"], &["PROOF-653"]),
    ("n13-moved", &["PROOF-652"], &["PROOF-653"]),
    ("n1-payment", &["PROOF-305", "PROOF-922"], &["PROOF-304"]),
    ("n2-payment", &["PROOF-498"], &["PROOF-306", "PROOF-308"]),
    ("n4-payment", &["PROOF-1133"], &["PROOF-316"]),
    ("n8-payment", &["PROOF-923", "PROOF-330"], &["PROOF-322"]),
    ("n13-skip", &["PROOF-920"], &["PROOF-653"]),
    ("n13-repeat", &["PROOF-921"], &["PROOF-653"]),
];
/// Those of [`HALVES`] on a table with payments.
const ON_PAYMENTS: [&str; 6] = ["n1-payment", "n2-payment", "n4-payment", "n8-payment", "n13-skip", "n13-repeat"];

/// The cases that reproduce an entry of `BREAKS.md`, the N11 ones aside.
fn entry(id: &str) -> Option<&'static str> {
    match id {
        "n1" | "n1-payment" => Some("B-002"),
        "n2-flip-egress" | "n2-flip-dlq" | "n2-zero-egress" | "n2-zero-dlq" | "n2-payment" => Some("B-003"),
        "n3-middle-resealed" | "n3-middle-cleared" => Some("B-004"),
        "n4-whole" | "n4-trimmed" | "n4-payment" => Some("B-006"),
        "n9-amount" | "n9-tick" => Some("B-007"),
        "n10" => Some("B-008"),
        "n12" => Some("B-009"),
        "n13-epoch" | "n13-moved" | "n13-skip" | "n13-repeat" => Some("B-012"),
        _ => None,
    }
}

fn refuses(_: &Path) -> RawEnd {
    RawEnd { result: Err(NcError::new("NC-E-INVARIANT", "an engine that refuses")), first_record: None }
}

// An engine that was fixed turns the raw half red and names the entry that is stale.
// @spec NC-GYM-CARD-PROOF-305, NC-GYM-CARD-PROOF-309, NC-GYM-CARD-PROOF-310, NC-GYM-CARD-PROOF-311, NC-GYM-CARD-PROOF-315, NC-GYM-CARD-PROOF-317, NC-GYM-CARD-PROOF-320, NC-GYM-CARD-PROOF-323, NC-GYM-CARD-PROOF-325, NC-GYM-CARD-PROOF-326, NC-GYM-CARD-PROOF-327, NC-GYM-CARD-PROOF-328, NC-GYM-CARD-PROOF-330, NC-GYM-CARD-PROOF-339, NC-GYM-CARD-PROOF-497, NC-GYM-CARD-PROOF-498, NC-GYM-CARD-PROOF-499, NC-GYM-CARD-PROOF-500, NC-GYM-CARD-PROOF-501, NC-GYM-CARD-PROOF-502, NC-GYM-CARD-PROOF-651, NC-GYM-CARD-PROOF-652
#[test]
fn when_the_bare_engine_refuses_instead_every_raw_assertion_fails_and_a_documented_break_is_called_stale() {
    for (id, raw, _) in HALVES.into_iter().chain([("n12", &["PROOF-339"][..], &[][..])]) {
        let mut sides = Tampered { raw: Some(refuses), ..Tampered::default() };
        let checks = fails("engine-refuses", id, raw, &mut sides);
        if let Some(entry) = entry(id) {
            let named = checks.iter().any(|c| raw.contains(&c.assertion) && c.detail.contains("stale") && c.detail.contains(entry));
            assert!(named, "{id} does not say that {entry} is stale: {checks:?}");
        }
    }
}

fn no_guard(dir: &Path) -> GuardedEnd {
    let manifest = Manifest::read(&dir.join(files::MANIFEST)).unwrap();
    match raw_run(dir, &manifest, &Options::default(), &mut NoWrappers).result {
        Ok(_) => GuardedEnd { text: "start      fresh\n".into(), ..GuardedEnd::default() },
        Err(e) => GuardedEnd { exit: e.exit_code, code: Some(e.code.into()), message: e.detail, ..GuardedEnd::default() },
    }
}

// @spec NC-GYM-CARD-PROOF-304, NC-GYM-CARD-PROOF-312, NC-GYM-CARD-PROOF-313, NC-GYM-CARD-PROOF-314, NC-GYM-CARD-PROOF-316, NC-GYM-CARD-PROOF-319, NC-GYM-CARD-PROOF-322, NC-GYM-CARD-PROOF-324, NC-GYM-CARD-PROOF-329, NC-GYM-CARD-PROOF-340, NC-GYM-CARD-PROOF-653
#[test]
fn when_nothing_guards_the_run_every_assertion_that_requires_a_refusal_or_a_failed_check_fails() {
    // N7 is the engine's own refusal; N2, N5 and N9 require exit 0.
    let guarded = HALVES.into_iter().filter(|(id, ..)| !["n2", "n5", "n7", "n9"].iter().any(|n| id.starts_with(n)));
    for (id, _, specs) in guarded.chain([("n12", &[][..], &["PROOF-340"][..])]) {
        fails("no-guard", id, specs, &mut Tampered { guarded: Some(no_guard), ..Tampered::default() });
    }
}

/// Every assertion that requires a refusal with exit 65, its code name and the files that must be unchanged.
const REFUSALS: [(&str, &str, &str, &[&str]); 16] = [
    ("n1", "PROOF-304", "CARD-E-IMAGE-FOREIGN", EVERY_FILE),
    ("n4-whole", "PROOF-314", "CARD-E-IMAGES-LOST", SINKS),
    ("n4-trimmed", "PROOF-316", "CARD-E-IMAGES-LOST", SINKS),
    ("n6", "PROOF-319", "CARD-E-IMAGE-FOREIGN", EVERY_FILE),
    ("n7-egress", "PROOF-321", "NC-E-SINK-SHORT", SINKS),
    ("n7-dlq", "PROOF-321", "NC-E-SINK-SHORT", SINKS),
    ("n8-no-final-checkpoint", "PROOF-322", "CARD-E-STREAM-END", &[]),
    ("n8-cut", "PROOF-324", "CARD-E-STREAM-END", &[]),
    ("n12", "PROOF-340", "CARD-E-IMAGE-UNTAGGED", EVERY_FILE),
    ("n13-epoch", "PROOF-653", "CARD-E-IMAGE-FOREIGN", EVERY_FILE),
    ("n13-moved", "PROOF-653", "CARD-E-IMAGE-FOREIGN", EVERY_FILE),
    ("n1-payment", "PROOF-304", "CARD-E-IMAGE-FOREIGN", EVERY_FILE),
    ("n4-payment", "PROOF-316", "CARD-E-IMAGES-LOST", SINKS),
    ("n8-payment", "PROOF-322", "CARD-E-STREAM-END", &[]),
    ("n13-skip", "PROOF-653", "CARD-E-IMAGE-FOREIGN", EVERY_FILE),
    ("n13-repeat", "PROOF-653", "CARD-E-IMAGE-FOREIGN", EVERY_FILE),
];
const SINKS: &[&str] = &[files::EGRESS, files::DLQ];
const EVERY_FILE: &[&str] = &[files::EGRESS, files::DLQ, files::INGRESS, files::MANIFEST, "epochs.tsv", files::IMAGE_A, "a-new-file"];

/// One byte more at the end of a file, which is made when it is missing.
fn touch(path: &Path) {
    let mut bytes = std::fs::read(path).unwrap_or_default();
    bytes.push(1);
    std::fs::write(path, bytes).unwrap();
}

// @spec NC-GYM-CARD-PROOF-496
#[test]
fn a_refusal_with_exit_65_and_another_code_name_fails_the_guarded_half() {
    for (id, spec, ..) in REFUSALS {
        for code in [Some("CARD-E-MANIFEST".to_string()), None] {
            let after = move |_: &Path, end: GuardedEnd| GuardedEnd { exit: 65, code: code.clone(), ..end };
            fails("wrong-code", id, &[spec], &mut Tampered { after_guarded: Some(Box::new(after)), ..Tampered::default() });
        }
    }
}

// @spec NC-GYM-CARD-PROOF-304, NC-GYM-CARD-PROOF-314, NC-GYM-CARD-PROOF-316, NC-GYM-CARD-PROOF-319, NC-GYM-CARD-PROOF-322, NC-GYM-CARD-PROOF-324, NC-GYM-CARD-PROOF-340, NC-GYM-CARD-PROOF-653
#[test]
fn the_right_code_name_with_another_exit_than_65_fails_the_guarded_half() {
    for (id, spec, code, _) in REFUSALS {
        for exit in [0, 1, 74] {
            let after = move |_: &Path, end: GuardedEnd| GuardedEnd { exit, code: Some(code.into()), ..end };
            fails("wrong-exit", id, &[spec], &mut Tampered { after_guarded: Some(Box::new(after)), ..Tampered::default() });
        }
    }
}

// @spec NC-GYM-CARD-PROOF-306, NC-GYM-CARD-PROOF-307, NC-GYM-CARD-PROOF-318, NC-GYM-CARD-PROOF-503, NC-GYM-CARD-PROOF-504
#[test]
fn a_run_that_refuses_or_fails_where_exit_0_is_required_fails_even_when_its_outputs_are_the_right_ones() {
    let exit_0 = HALVES.into_iter().filter(|(id, ..)| ["n2", "n5", "n9"].iter().any(|n| id.starts_with(n)));
    for (id, _, guarded) in exit_0 {
        // What `compare` names does not depend on the exit.
        let specs: Vec<&str> = guarded.iter().copied().filter(|s| *s != "PROOF-308").collect();
        for (exit, code) in [(65, Some("CARD-E-IMAGE-FOREIGN")), (1, None)] {
            let after = move |_: &Path, end: GuardedEnd| GuardedEnd { exit, code: code.map(str::to_owned), ..end };
            fails("not-0", id, &specs, &mut Tampered { after_guarded: Some(Box::new(after)), ..Tampered::default() });
        }
    }
}

// @spec NC-GYM-CARD-PROOF-312, NC-GYM-CARD-PROOF-313, NC-GYM-CARD-PROOF-329
#[test]
fn the_required_failed_check_with_exit_0_fails_the_guarded_half() {
    for (id, _, specs) in HALVES.into_iter().filter(|(id, ..)| id.starts_with("n3") || *id == "n10") {
        let after = |_: &Path, end: GuardedEnd| GuardedEnd { exit: 0, ..end };
        fails("exit-0", id, specs, &mut Tampered { after_guarded: Some(Box::new(after)), ..Tampered::default() });
    }
}

// @spec NC-GYM-CARD-PROOF-304, NC-GYM-CARD-PROOF-314, NC-GYM-CARD-PROOF-316, NC-GYM-CARD-PROOF-319, NC-GYM-CARD-PROOF-321, NC-GYM-CARD-PROOF-340, NC-GYM-CARD-PROOF-653
#[test]
fn a_refusal_with_the_right_code_that_touched_a_file_its_line_names_fails_the_guarded_half() {
    for (id, spec, _, unchanged) in REFUSALS {
        for name in unchanged {
            let after = move |dir: &Path, end| {
                touch(&dir.join(name));
                end
            };
            fails("touched", id, &[spec], &mut Tampered { after_guarded: Some(Box::new(after)), ..Tampered::default() });
        }
    }
}

// @spec NC-GYM-CARD-PROOF-502
#[test]
fn a_raw_refusal_of_a_short_sink_that_touched_either_sink_fails() {
    for id in ["n7-egress", "n7-dlq"] {
        for name in SINKS {
            let after = move |dir: &Path, end| {
                touch(&dir.join(name));
                end
            };
            fails("raw-touched", id, &["PROOF-502"], &mut Tampered { after_raw: Some(Box::new(after)), ..Tampered::default() });
        }
    }
}

// @spec NC-GYM-CARD-PROOF-304, NC-GYM-CARD-PROOF-319, NC-GYM-CARD-PROOF-340, NC-GYM-CARD-PROOF-653
#[test]
fn a_refusal_that_removed_a_savepoint_image_fails_where_every_file_must_be_unchanged() {
    for (id, spec) in [("n1", "PROOF-304"), ("n6", "PROOF-319"), ("n12", "PROOF-340"), ("n13-epoch", "PROOF-653"), ("n13-moved", "PROOF-653")] {
        let after = |dir: &Path, end| {
            let image = [files::IMAGE_A, files::IMAGE_B].map(|i| dir.join(i)).into_iter().find(|i| i.exists());
            std::fs::remove_file(image.expect("an image to remove")).unwrap();
            end
        };
        fails("image-gone", id, &[spec], &mut Tampered { after_guarded: Some(Box::new(after)), ..Tampered::default() });
    }
}

// @spec NC-GYM-CARD-PROOF-312, NC-GYM-CARD-PROOF-313, NC-GYM-CARD-PROOF-329
#[test]
fn exit_1_for_another_failed_check_than_the_required_one_fails_the_guarded_half() {
    for (id, spec) in [("n3-middle-resealed", "PROOF-312"), ("n3-last-cleared", "PROOF-313"), ("n10", "PROOF-329")] {
        let after = |_: &Path, end| GuardedEnd { exit: 1, failed: vec!["DeadLetters: required Number(1), found Number(0)".into()], ..end };
        fails("other-check", id, &[spec], &mut Tampered { after_guarded: Some(Box::new(after)), ..Tampered::default() });
    }
}

// @spec NC-GYM-CARD-PROOF-305, NC-GYM-CARD-PROOF-330, NC-GYM-CARD-PROOF-341
#[test]
fn a_disagreement_with_the_oracle_fails_every_assertion_that_asks_it() {
    let of_330 = HALVES.into_iter().filter(|(_, raw, _)| raw.contains(&"PROOF-330")).map(|(id, ..)| (id, "PROOF-330"));
    for (id, spec) in of_330.chain([("n1", "PROOF-305"), ("n1-payment", "PROOF-305"), ("n12", "PROOF-341")]) {
        let checks = fails("oracle", id, &[spec], &mut Tampered { oracle: Some("egress record 3 differs"), ..Tampered::default() });
        assert!(checks.iter().any(|c| c.assertion == spec && c.detail.contains("egress record 3 differs")), "{checks:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-306, NC-GYM-CARD-PROOF-307
#[test]
fn a_digest_that_does_not_show_the_damage_fails_the_guarded_half_of_n2() {
    for (id, spec) in [("n2-flip-egress", "PROOF-306"), ("n2-flip-dlq", "PROOF-306"), ("n2-zero-egress", "PROOF-307"), ("n2-zero-dlq", "PROOF-307"), ("n2-payment", "PROOF-306")] {
        let mut sides = Tampered { digest: Some(Box::new(|_, _| [7; 32])), ..Tampered::default() };
        // The text of the run carries the digest too.
        sides.after_guarded = Some(Box::new(|_, end| GuardedEnd { text: format!("start      fresh\ndigest     {}\n", "07".repeat(32)), ..end }));
        fails("same-digest", id, &[spec], &mut sides);
    }
}

// @spec NC-GYM-CARD-PROOF-315, NC-GYM-CARD-PROOF-318, NC-GYM-CARD-PROOF-501, NC-GYM-CARD-PROOF-503, NC-GYM-CARD-PROOF-504, NC-GYM-CARD-PROOF-651
#[test]
fn outputs_that_are_not_those_of_the_undisturbed_run_fail_the_assertions_that_require_them() {
    for (id, specs) in [
        ("n4-whole", &["PROOF-315"][..]),
        ("n5-older", &["PROOF-318", "PROOF-501"]),
        ("n5-newer", &["PROOF-318", "PROOF-501"]),
        ("n9-amount", &["PROOF-503"]),
        ("n9-tick", &["PROOF-504"]),
        ("n13-epoch", &["PROOF-651"]),
    ] {
        let mut n = 0u8;
        let every_digest_another = move |_: &Path, _| {
            n += 1;
            [n; 32]
        };
        let text = |_: &Path, end: GuardedEnd| {
            let kept: String = end.text.lines().filter(|l| !l.starts_with("digest")).map(|l| format!("{l}\n")).collect();
            GuardedEnd { text: format!("{kept}digest     {}\n", "ff".repeat(32)), ..end }
        };
        let mut sides = Tampered { digest: Some(Box::new(every_digest_another)), after_guarded: Some(Box::new(text)), ..Tampered::default() };
        fails("other-outputs", id, specs, &mut sides);
    }
}

// @spec NC-GYM-CARD-PROOF-318
#[test]
fn a_start_line_that_names_another_resume_point_fails_the_guarded_half_of_n5() {
    for id in ["n5-older", "n5-newer"] {
        for line in ["start      fresh", "start      resumed from epoch 1 at record 1"] {
            let after = move |_: &Path, end: GuardedEnd| {
                let digest = end.text.lines().last().unwrap();
                GuardedEnd { text: format!("{line}\n{digest}\n"), ..end }
            };
            fails("start-line", id, &["PROOF-318"], &mut Tampered { after_guarded: Some(Box::new(after)), ..Tampered::default() });
        }
    }
}

// @spec NC-GYM-CARD-PROOF-308
#[test]
fn compare_that_names_nothing_or_a_neighbour_of_the_damaged_record_or_the_other_sink_fails_n2() {
    for id in ["n2-flip-egress", "n2-flip-dlq", "n2-zero-egress", "n2-zero-dlq", "n2-payment"] {
        for wrong in [
            (|_| None) as fn(Option<(SinkName, u64)>) -> Option<(SinkName, u64)>,
            |named| named.map(|(sink, index)| (sink, index + 1)),
            |named| named.map(|(sink, index)| (sink, index.wrapping_sub(1))),
            |named| named.map(|(sink, index)| (if sink == SinkName::Egress { SinkName::Dlq } else { SinkName::Egress }, index)),
        ] {
            fails("compare", id, &["PROOF-308"], &mut Tampered { compare: Some(wrong), ..Tampered::default() });
        }
    }
}

/// Whether some raw check of the case says that this entry of `BREAKS.md` is stale.
fn stale(checks: &[Check], entry: &str) -> bool {
    checks.iter().any(|c| !c.holds && c.detail.contains("stale") && c.detail.contains(entry))
}

/// The sinks of an undisturbed bare run over an ingress.
fn undisturbed_egress(name: &str, manifest: &Manifest, ingress: &[u8]) -> Vec<u8> {
    let dir = scratch(name);
    std::fs::write(dir.join(files::INGRESS), ingress).unwrap();
    raw_run(&dir, manifest, &Options::default(), &mut NoWrappers).result.unwrap();
    std::fs::read(dir.join(files::EGRESS)).unwrap()
}

// The run tag alone makes the state differ from the first stream's, so the sinks have to be looked at.
// @spec NC-GYM-CARD-PROOF-497
#[test]
fn n1_fails_when_the_mixed_run_left_the_egress_of_either_stream_alone() {
    let (base, manifest, _) = short();
    let first = undisturbed_egress("first-stream-alone", manifest, base);
    let ingress = |dir: &Path| std::fs::read(dir.join(files::INGRESS)).unwrap();
    for second in [false, true] {
        let first = first.clone();
        let after = move |dir: &Path, end| {
            let alone = if second { undisturbed_egress("second-stream-alone", &short().1, &ingress(dir)) } else { first.clone() };
            std::fs::write(dir.join(files::EGRESS), alone).unwrap();
            end
        };
        let checks = fails("one-stream", "n1", &["PROOF-497"], &mut Tampered { after_raw: Some(Box::new(after)), ..Tampered::default() });
        assert!(stale(&checks, "B-002"), "{checks:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-498
#[test]
fn n2_fails_when_the_raw_run_repaired_either_sink() {
    for (id, sink) in [("n2-flip-egress", files::EGRESS), ("n2-zero-egress", files::EGRESS), ("n2-flip-dlq", files::DLQ), ("n2-zero-dlq", files::DLQ), ("n2-payment", files::DLQ)] {
        let mut sides = Tampered::default();
        let committed = sides.inner.committed.clone();
        sides.after_raw = Some(Box::new(move |dir: &Path, end| {
            let path = dir.join(sink);
            let mut healed = std::fs::read(&path).unwrap();
            let good = &committed.borrow()[sink];
            healed[..good.len()].copy_from_slice(good);
            std::fs::write(path, healed).unwrap();
            end
        }));
        let checks = fails("healed", id, &["PROOF-498"], &mut sides);
        assert!(stale(&checks, "B-003"), "{checks:?}");
    }
}

fn with_report(end: RawEnd, change: fn(&mut RunReport)) -> RawEnd {
    let mut end = end;
    if let Ok(report) = &mut end.result {
        change(report);
    }
    end
}

/// Rewrites an image file with other slots, as a valid image.
fn rewrite(path: &Path, change: impl FnOnce(&mut [u8])) {
    let mut image = Image::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    change(&mut image.slots);
    let h = &image.header;
    let table = StateTable::new(h.slot_count);
    table.load(&image.slots);
    let header = CommitHeader {
        epoch_id: h.epoch_id,
        ingress_record_offset: h.ingress_record_offset,
        egress_record_offset: h.egress_record_offset,
        dlq_record_offset: h.dlq_record_offset,
        barrier_timestamp_ns: h.barrier_timestamp_ns,
        slab_write_offset: h.slab_write_offset,
    };
    std::fs::write(path, savepoint::image(&table, h.profile_id, &header)).unwrap();
}

/// Sets `ticks_ignored`, bytes 24 to 27 of the slot `WORLD`, in both images.
fn ignored(dir: &Path, ticks: u32) {
    for name in [files::IMAGE_A, files::IMAGE_B] {
        rewrite(&dir.join(name), |slots| slots[24..28].copy_from_slice(&ticks.to_le_bytes()));
    }
}

// A raw run that succeeds or fails as required and is wrong in the one fact the line names.
// @spec NC-GYM-CARD-PROOF-309, NC-GYM-CARD-PROOF-310, NC-GYM-CARD-PROOF-311, NC-GYM-CARD-PROOF-315, NC-GYM-CARD-PROOF-317, NC-GYM-CARD-PROOF-320, NC-GYM-CARD-PROOF-323, NC-GYM-CARD-PROOF-325, NC-GYM-CARD-PROOF-326, NC-GYM-CARD-PROOF-327, NC-GYM-CARD-PROOF-328, NC-GYM-CARD-PROOF-339, NC-GYM-CARD-PROOF-499, NC-GYM-CARD-PROOF-500, NC-GYM-CARD-PROOF-501, NC-GYM-CARD-PROOF-502, NC-GYM-CARD-PROOF-651, NC-GYM-CARD-PROOF-652
#[test]
fn a_raw_run_that_is_wrong_in_the_one_fact_a_line_names_fails_that_line() {
    type Change = fn(&Path, RawEnd) -> RawEnd;
    let resumed_elsewhere: Change = |_, end| RawEnd { first_record: Some(1), ..end };
    let started_over: Change = |_, end| RawEnd { first_record: Some(0), ..end };
    let other_epoch: Change = |_, end| with_report(end, |r| r.last_epoch = 1);
    let one_commit_more: Change = |_, end| with_report(end, |r| r.epochs_committed += 1);
    let one_record_more: Change = |_, end| with_report(end, |r| r.records_in += 1);
    let other_error: Change = |_, end| RawEnd { result: Err(NcError::new("NC-E-INPUT-MISMATCH", "another refusal")), ..end };
    let no_dead_letters: Change = |dir, end| {
        std::fs::write(dir.join(files::DLQ), []).unwrap();
        end
    };
    let egress_as_exported: Change = |dir, end| {
        let of = |name| validate_bytes(&std::fs::read(dir.join(name)).ok()?).ok().map(|h| (h.epoch_id, h.egress_record_offset));
        let (_, records) = [files::IMAGE_A, files::IMAGE_B].into_iter().filter_map(of).max().unwrap();
        let path = dir.join(files::EGRESS);
        let egress = std::fs::read(&path).unwrap();
        std::fs::write(path, &egress[..records as usize * 128]).unwrap();
        end
    };
    let whole_egress: Change = |dir, end| {
        let (base, manifest, _) = short();
        std::fs::write(dir.join(files::EGRESS), undisturbed_egress("whole-egress", manifest, base)).unwrap();
        end
    };
    // One record committed before is still there.
    let one_kept: Change = |dir, end| {
        let (base, manifest, _) = short();
        let mut egress = std::fs::read(dir.join(files::EGRESS)).unwrap();
        egress.extend_from_slice(&undisturbed_egress("one-kept", manifest, base)[128..256]);
        std::fs::write(dir.join(files::EGRESS), egress).unwrap();
        end
    };
    let other_reason: Change = |dir, end| {
        let path = dir.join(files::DLQ);
        let mut dlq = std::fs::read(&path).unwrap();
        dlq.chunks_exact_mut(128).for_each(|r| r[46] ^= 0x40);
        std::fs::write(path, dlq).unwrap();
        end
    };
    let one_dead_letter_less: Change = |dir, end| {
        let path = dir.join(files::DLQ);
        let dlq = std::fs::read(&path).unwrap();
        std::fs::write(path, &dlq[..dlq.len() - 128]).unwrap();
        end
    };
    let one_commit_less: Change = |_, end| with_report(end, |r| r.epochs_committed -= 1);
    let no_tick_ignored: Change = |dir, end| {
        ignored(dir, 0);
        end
    };
    let two_ticks_ignored: Change = |dir, end| {
        ignored(dir, 2);
        end
    };
    let sinks_cut: Change = |dir, end| {
        std::fs::write(dir.join(files::EGRESS), []).unwrap();
        end
    };
    let changes = [
        ("n3-middle-stale", "PROOF-309", no_dead_letters),
        ("n3-middle-stale", "PROOF-309", other_reason),
        ("n3-middle-stale", "PROOF-309", one_commit_less),
        ("n3-middle-resealed", "PROOF-310", no_dead_letters),
        ("n3-middle-resealed", "PROOF-310", other_reason),
        ("n3-middle-resealed", "PROOF-310", one_dead_letter_less),
        ("n3-middle-cleared", "PROOF-310", other_reason),
        ("n3-middle-cleared", "PROOF-310", one_dead_letter_less),
        ("n3-middle-resealed", "PROOF-311", one_commit_more),
        ("n3-last-cleared", "PROOF-311", one_commit_more),
        ("n3-last-stale", "PROOF-499", other_epoch),
        ("n3-last-resealed", "PROOF-500", other_epoch),
        ("n4-whole", "PROOF-315", resumed_elsewhere),
        ("n4-trimmed", "PROOF-317", whole_egress),
        ("n4-trimmed", "PROOF-317", one_kept),
        ("n5-older", "PROOF-501", resumed_elsewhere),
        ("n5-newer", "PROOF-501", resumed_elsewhere),
        ("n6", "PROOF-320", other_error),
        ("n7-egress", "PROOF-502", other_error),
        ("n7-dlq", "PROOF-502", sinks_cut),
        ("n8-no-final-checkpoint", "PROOF-323", egress_as_exported),
        ("n8-cut", "PROOF-325", other_error),
        ("n9-amount", "PROOF-326", no_dead_letters),
        ("n9-amount", "PROOF-326", other_reason),
        ("n9-tick", "PROOF-327", no_tick_ignored),
        ("n9-tick", "PROOF-327", two_ticks_ignored),
        ("n10", "PROOF-328", one_record_more),
        ("n12", "PROOF-339", resumed_elsewhere),
        ("n13-epoch", "PROOF-651", resumed_elsewhere),
        ("n13-epoch", "PROOF-651", started_over),
        ("n13-epoch", "PROOF-651", other_error),
        ("n13-moved", "PROOF-652", resumed_elsewhere),
        ("n13-moved", "PROOF-652", started_over),
        ("n13-moved", "PROOF-652", other_error),
        ("n13-moved", "PROOF-652", whole_egress),
    ];
    for (id, spec, change) in changes {
        let checks = fails("one-fact", id, &[spec], &mut Tampered { after_raw: Some(Box::new(change)), ..Tampered::default() });
        assert!(spec != "PROOF-310" || stale(&checks, "B-004"), "{checks:?}");
        assert!(!id.starts_with("n13") || stale(&checks, "B-012"), "{checks:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-341
#[test]
fn n12_fails_when_run_fresh_does_not_exit_0() {
    let after = |_: &Path, end: GuardedEnd| if end.exit == 0 { GuardedEnd { exit: 2, ..end } } else { end };
    fails("fresh-exit", "n12", &["PROOF-341"], &mut Tampered { after_guarded: Some(Box::new(after)), ..Tampered::default() });
}

// The design requires the message to name the way on.
// @spec NC-GYM-CARD-PROOF-340
#[test]
fn n12_fails_when_the_refusal_does_not_name_fresh() {
    let after = |_: &Path, end: GuardedEnd| GuardedEnd { message: "untagged".into(), ..end };
    fails("no-hint", "n12", &["PROOF-340"], &mut Tampered { after_guarded: Some(Box::new(after)), ..Tampered::default() });
}

// ---- Streams, manifests and how a run is made ---------------------------------------------------

/// The altered records of an edit that keeps the length: positions where the bytes differ.
fn altered(base: &[u8], edited: &Edited) -> Vec<u64> {
    assert_eq!(base.len(), edited.bytes.len(), "{}", edited.label);
    base.chunks_exact(128).zip(edited.bytes.chunks_exact(128)).enumerate().filter(|(_, (a, b))| a != b).map(|(i, _)| i as u64).collect()
}

/// `r` with the fields a line of §10 may change taken from `like`.
fn but_for(r: &WireRecord, like: &WireRecord, field: fn(&mut WireRecord, &WireRecord)) -> [u8; 128] {
    let mut r = *r;
    (r.record_flags, r.record_crc32) = (like.record_flags, like.record_crc32);
    field(&mut r, like);
    *to_bytes(&r)
}

// @spec NC-GYM-CARD-PROOF-304, NC-GYM-CARD-PROOF-305, NC-GYM-CARD-PROOF-497
#[test]
fn the_stream_of_n1_differs_only_in_amounts_of_sealed_records_and_in_egress_on_both_sides_of_the_cursor() {
    let (base, _, prediction) = short();
    let cursor = prediction.barriers[4].position + 1;
    let edited = edit::amounts(base, cursor, &prediction.egress);
    let (before, after) = (records(base), records(&edited.bytes));
    let changed = altered(base, &edited);
    for &p in &changed {
        let (a, b) = (&before[p as usize], &after[p as usize]);
        assert!(is_sealed(b) && a.primary_value != b.primary_value && b.primary_value > 0, "record {p}");
        assert_eq!(but_for(a, b, |r, like| r.primary_value = like.primary_value), *to_bytes(b), "record {p}");
    }
    for side in [0..cursor, cursor..u64::MAX] {
        assert!(changed.iter().any(|p| side.contains(p) && prediction.egress.contains(p)), "no egress record changes in {side:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-309, NC-GYM-CARD-PROOF-310, NC-GYM-CARD-PROOF-312, NC-GYM-CARD-PROOF-313, NC-GYM-CARD-PROOF-499, NC-GYM-CARD-PROOF-500
#[test]
fn a_forged_checkpoint_carries_epoch_2_to_the_63_and_the_crc_the_case_names_and_nothing_else_changes() {
    assert_eq!(FORGED_EPOCH, 0x8000_0000_0000_0000);
    let base = &short().0;
    let before = records(base);
    let checkpoints = positions(&before, status::CHECKPOINT);
    for place in [Place::Middle, Place::Last] {
        for crc in [Crc::Stale, Crc::Resealed, Crc::Cleared] {
            let edited = edit::forged_epoch(base, place, crc);
            assert_eq!(altered(base, &edited), [edited.at]);
            let nth = checkpoints.iter().position(|&p| p as u64 == edited.at).expect("a CHECKPOINT");
            match place {
                Place::Last => assert_eq!(nth, checkpoints.len() - 1),
                // Some epochs commit before it, and more than one CHECKPOINT follows.
                Place::Middle => assert!(nth > 0 && nth + 2 < checkpoints.len()),
            }
            let (a, b) = (&before[edited.at as usize], &records(&edited.bytes)[edited.at as usize]);
            assert_eq!(b.sequence_id, FORGED_EPOCH);
            assert_eq!(but_for(a, b, |r, like| r.sequence_id = like.sequence_id), *to_bytes(b));
            match crc {
                Crc::Stale => assert_eq!((b.record_flags, b.record_crc32), (a.record_flags, a.record_crc32)),
                Crc::Resealed => assert!(is_sealed(b)),
                Crc::Cleared => assert_eq!((b.record_flags & NC_RECFLAG_CRC_PRESENT, b.record_crc32), (0, 0)),
            }
        }
    }
}

// @spec NC-GYM-CARD-PROOF-316, NC-GYM-CARD-PROOF-317, NC-GYM-CARD-PROOF-322, NC-GYM-CARD-PROOF-323, NC-GYM-CARD-PROOF-324, NC-GYM-CARD-PROOF-325
#[test]
fn the_shortened_streams_lose_exactly_what_their_case_names() {
    let (base, _, prediction) = short();
    let cursor = prediction.barriers[3].position + 1;
    assert_eq!(edit::from_cursor(base, cursor).bytes, base[cursor as usize * 128..]);

    let last = prediction.barriers.last().unwrap().position;
    let edited = edit::without_final_checkpoint(base);
    let mut wanted = base.clone();
    wanted.drain(last as usize * 128..(last as usize + 1) * 128);
    assert_eq!((edited.at, &edited.bytes), (last, &wanted));
    let remaining = prediction.barriers[prediction.barriers.len() - 2].position;
    assert!(prediction.egress.iter().any(|&p| p > remaining), "no approval after the last remaining CHECKPOINT");

    let edited = edit::cut_inside_last_record(base);
    assert!(base.starts_with(&edited.bytes));
    assert!((1..128).contains(&(base.len() - edited.bytes.len())));
}

// @spec NC-GYM-CARD-PROOF-326, NC-GYM-CARD-PROOF-327, NC-GYM-CARD-PROOF-503, NC-GYM-CARD-PROOF-504
#[test]
fn the_records_of_n9_lose_flag_and_crc_and_differ_in_the_amount_or_the_timestamp_alone() {
    let base = &short().0;
    let before = records(base);
    let one = |edited: &Edited| {
        assert_eq!(altered(base, edited), [edited.at]);
        let r = records(&edited.bytes)[edited.at as usize];
        assert_eq!((r.record_flags & NC_RECFLAG_CRC_PRESENT, r.record_crc32), (0, 0));
        (before[edited.at as usize], r)
    };
    let (a, b) = one(&edit::amount_without_crc(base));
    assert!([Some(RecordKind::AuthDecide), Some(RecordKind::AuthRecord)].contains(&RecordKind::from_code(a.category_code, 1)));
    assert!(a.status_flag == status::NORMAL && a.primary_value != b.primary_value && b.primary_value > 0);
    assert_eq!(but_for(&a, &b, |r, like| r.primary_value = like.primary_value), *to_bytes(&b));

    let edited = edit::tick_back_without_crc(base);
    let (a, b) = one(&edited);
    let previous = before[..edited.at as usize].iter().rfind(|r| r.status_flag == status::TICK).expect("a TICK before it");
    assert!(a.status_flag == status::TICK && b.timestamp_ns < previous.timestamp_ns);
    assert_eq!(but_for(&a, &b, |r, like| r.timestamp_ns = like.timestamp_ns), *to_bytes(&b));
}

// @spec NC-GYM-CARD-PROOF-328, NC-GYM-CARD-PROOF-329
#[test]
fn the_inserted_end_of_stream_is_accepted_and_stands_directly_after_a_checkpoint_in_the_middle() {
    let (base, _, prediction) = short();
    let edited = edit::end_in_the_middle(base);
    let at = edited.at as usize;
    let mut without = records(&edited.bytes);
    let inserted = without.remove(at);
    assert_eq!(bytes(&without), *base);
    assert_eq!(to_bytes(&inserted), to_bytes(&end_of_stream(inserted.timestamp_ns)));
    let nth = prediction.barriers.iter().position(|b| b.position + 1 == edited.at).expect("directly after a CHECKPOINT");
    assert!(nth > 0 && nth + 1 < prediction.barriers.len());
}

// @spec NC-GYM-CARD-PROOF-339, NC-GYM-CARD-PROOF-340, NC-GYM-CARD-PROOF-341
#[test]
fn the_stream_of_n12_keeps_its_records_and_has_its_first_checkpoint_directly_before_its_first_tick() {
    let base = &short().0;
    let edited = edit::checkpoint_before_first_tick(base);
    let (before, mut after) = (records(base), records(&edited.bytes));
    let first = |r: &[WireRecord], s| positions(r, s)[0];
    assert_eq!(first(&after, status::CHECKPOINT) + 1, first(&after, status::TICK));
    let moved = after.remove(first(&after, status::CHECKPOINT));
    after.insert(first(&before, status::CHECKPOINT), moved);
    assert_eq!(bytes(&after), *base);
    assert_eq!(to_bytes(&moved), to_bytes(&checkpoint(1, moved.timestamp_ns)));
}

// @spec NC-GYM-CARD-PROOF-303
#[test]
fn the_attacks_start_from_short_and_those_on_the_dlq_from_hostile_short() {
    for (id, ..) in HALVES.into_iter().filter(|(id, ..)| !ON_PAYMENTS.contains(id)).chain([("n12", &[][..], &[][..])]) {
        let mut sides = StandIn::default();
        attack("base", id, &mut sides);
        let wanted = if id.ends_with("-dlq") { "hostile-short" } else { "short" };
        let (wanted, asked) = (fixture(wanted).unwrap(), &sides.streams);
        assert!(!asked.is_empty(), "{id}");
        for stream in asked {
            // N6 needs a second stream with another N; nothing else of `short` changes.
            let same_n = nc_gym_card::world::WorldParams { approvals_per_account: wanted.params.approvals_per_account, ..stream.params.clone() };
            assert_eq!((&same_n, &stream.mutations), (&wanted.params, &wanted.mutations), "{id}");
            assert!(id == "n6" || stream.params == wanted.params, "{id}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-495
#[test]
fn every_altered_stream_is_described_by_the_world_leaf_under_a_label_of_its_grammar() {
    let altered = ["n1", "n3-middle-stale", "n3-middle-resealed", "n3-middle-cleared", "n3-last-stale", "n3-last-resealed", "n3-last-cleared", "n4-trimmed", "n8-no-final-checkpoint", "n8-cut", "n9-amount", "n9-tick", "n10", "n12"];
    for id in altered {
        let mut sides = StandIn::default();
        attack("label", id, &mut sides);
        assert!(!sides.labels.is_empty(), "{id} wrote no manifest through describe");
        for label in &sides.labels {
            assert!((1..=64).contains(&label.len()) && label.bytes().all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-')), "{id}: {label:?}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-495
#[test]
fn the_manifest_of_an_altered_stream_is_edited_and_keeps_the_record_counts_of_the_base() {
    let (base, manifest, _) = short();
    let dir = scratch("describe");
    std::fs::write(dir.join(files::INGRESS), &edit::without_final_checkpoint(base).bytes).unwrap();
    let edited = CardYear { binary: EXE.into() }.describe(manifest, &dir, "no-final-checkpoint").unwrap();
    assert_eq!(edited, Manifest::read(&dir.join(files::MANIFEST)).unwrap());
    assert!(matches!(&edited.derivation, Derivation::Edited { label, .. } if label == "no-final-checkpoint"));
    assert_eq!(edited.records, manifest.records);
    assert_eq!(edited.ingress_bytes + 128, manifest.ingress_bytes);
}

/// Position and record count of the newest valid image in a snapshot: ingress, egress and DLQ offsets.
fn offsets(files: &Snapshot) -> (u64, u64, u64) {
    let header = |name| files.get(name).and_then(|f| validate_bytes(f).ok());
    let newest = [files::IMAGE_A, files::IMAGE_B].into_iter().filter_map(header).max_by_key(|h| h.epoch_id).expect("a valid image");
    (newest.ingress_record_offset, newest.egress_record_offset, newest.dlq_record_offset)
}

/// Requires `bad` to be the valid image `good` with epoch 0, this ingress offset and a header CRC to match.
fn forged(good: &[u8], bad: &[u8], offset: u64) {
    let (was, is) = (validate_bytes(good).unwrap(), validate_bytes(bad).expect("a valid image"));
    assert!(was.epoch_id > 0);
    assert_eq!((is.epoch_id, is.ingress_record_offset), (0, offset));
    // epoch_id is bytes 32 to 39, ingress_record_offset 40 to 47, header_crc32 124 to 127.
    let mut healed = bad.to_vec();
    for field in [32..48, 124..128] {
        healed[field.clone()].copy_from_slice(&good[field]);
    }
    assert!(healed == good, "more than the epoch, the ingress offset and the header CRC changed");
}

// @spec NC-GYM-CARD-PROOF-651, NC-GYM-CARD-PROOF-652
#[test]
fn the_image_of_n13_is_valid_and_differs_in_its_epoch_its_ingress_offset_and_its_header_crc_alone() {
    let (dir, ..) = finished("epoch-0", "short");
    let good = std::fs::read(rundir::image_path(&dir, 5)).unwrap();
    let cursor = validate_bytes(&good).unwrap().ingress_record_offset;
    forged(&good, &edit::epoch_0(&good, None), cursor);
    forged(&good, &edit::epoch_0(&good, Some(cursor + 7)), cursor + 7);
}

/// Requires what `found` differs in from `before` to be what the case is about, read from the files alone.
fn prepared(id: &str, before: &Snapshot, found: &Snapshot) {
    let base = &before[files::INGRESS];
    let edited = |edit: Edited| {
        assert!(found[files::INGRESS] == edit.bytes, "{id}: the ingress is not that of its edit");
        assert_eq!(changed(before, found), [files::INGRESS, files::MANIFEST], "{id}");
    };
    let sinks = |sink: &str| {
        let (_, egress, dlq) = offsets(before);
        let committed = (if sink == files::EGRESS { egress } else { dlq }) as usize * 128;
        assert!(committed > 0, "{id}: nothing of {sink} was committed");
        assert_eq!(changed(before, found), [sink], "{id}");
        (committed, &before[sink], &found[sink])
    };
    let epoch_of = |name: &str| validate_bytes(&before[name]).unwrap().epoch_id;
    let [older, newer] = if ["n4", "n5", "n13"].iter().any(|n| id.starts_with(n)) {
        let mut images = [files::IMAGE_A, files::IMAGE_B];
        images.sort_by_key(|name| epoch_of(name));
        images
    } else {
        [""; 2]
    };
    match id {
        "n1" => edited(edit::amounts(base, offsets(before).0, &short().2.egress)),
        "n2-flip-egress" | "n2-flip-dlq" => {
            let (committed, good, bad) = sinks(if id.ends_with("dlq") { files::DLQ } else { files::EGRESS });
            assert_eq!(good.len(), bad.len());
            let bits = |range: std::ops::Range<usize>| good[range.clone()].iter().zip(&bad[range]).map(|(a, b)| (a ^ b).count_ones()).sum::<u32>();
            assert_eq!((bits(0..committed), bits(0..good.len())), (1, 1), "{id}");
        }
        "n2-zero-egress" | "n2-zero-dlq" => {
            let (committed, good, bad) = sinks(if id.ends_with("dlq") { files::DLQ } else { files::EGRESS });
            assert!(bad[..committed].iter().all(|b| *b == 0) && bad[committed..] == good[committed..] && bad.len() == good.len(), "{id}");
        }
        "n3-middle-stale" => edited(edit::forged_epoch(base, Place::Middle, Crc::Stale)),
        "n3-middle-resealed" => edited(edit::forged_epoch(base, Place::Middle, Crc::Resealed)),
        "n3-middle-cleared" => edited(edit::forged_epoch(base, Place::Middle, Crc::Cleared)),
        "n3-last-stale" => edited(edit::forged_epoch(base, Place::Last, Crc::Stale)),
        "n3-last-resealed" => edited(edit::forged_epoch(base, Place::Last, Crc::Resealed)),
        "n3-last-cleared" => edited(edit::forged_epoch(base, Place::Last, Crc::Cleared)),
        "n4-whole" => assert_eq!(changed(before, found), [files::IMAGE_A, files::IMAGE_B]),
        "n4-trimmed" => {
            assert_eq!(changed(before, found), [files::INGRESS, files::MANIFEST, files::IMAGE_A, files::IMAGE_B]);
            assert!(!found.contains_key(files::IMAGE_A) && !found.contains_key(files::IMAGE_B));
            assert!(found[files::INGRESS] == edit::from_cursor(base, offsets(before).0).bytes);
        }
        "n5-older" => assert!(changed(before, found) == [older] && !found.contains_key(older)),
        "n5-newer" => assert!(changed(before, found) == [newer] && !found.contains_key(newer)),
        "n6" => {
            assert_eq!(changed(before, found), [files::INGRESS, files::MANIFEST]);
            let n = |files: &Snapshot| Manifest::parse(&files[files::MANIFEST]).unwrap().params.approvals_per_account;
            assert_ne!(n(before), n(found));
        }
        "n7-egress" | "n7-dlq" => {
            let (committed, good, cut) = sinks(if id.ends_with("dlq") { files::DLQ } else { files::EGRESS });
            assert!(cut.len() < committed && good.starts_with(cut), "{id}");
        }
        "n8-no-final-checkpoint" => edited(edit::without_final_checkpoint(base)),
        "n8-cut" => edited(edit::cut_inside_last_record(base)),
        "n9-amount" => edited(edit::amount_without_crc(base)),
        "n9-tick" => edited(edit::tick_back_without_crc(base)),
        "n10" => edited(edit::end_in_the_middle(base)),
        "n13-epoch" | "n13-moved" => {
            assert!(!found.contains_key(older) && changed(before, found).iter().collect::<BTreeSet<_>>() == BTreeSet::from([&older.to_string(), &newer.to_string()]));
            let cursor = offsets(before).0;
            // Otherwise a move by one record of any kind would be the right one.
            assert!(id == "n13-epoch" || next_approved(cursor) > cursor, "{id}: the record at {cursor} is itself the next approval");
            forged(&before[newer], &found[newer], if id == "n13-moved" { next_approved(cursor) + 1 } else { cursor });
        }
        // The stream was edited before the first life.
        "n12" => {
            assert!(changed(before, found).is_empty() && *base == edit::checkpoint_before_first_tick(&short().0).bytes);
            assert!(found.contains_key(files::IMAGE_A) || found.contains_key(files::IMAGE_B));
        }
        _ => panic!("{id} is not looked at"),
    }
}

// What an attack did is read from the directory that each half finds when it starts.
// @spec NC-GYM-CARD-PROOF-304, NC-GYM-CARD-PROOF-305, NC-GYM-CARD-PROOF-306, NC-GYM-CARD-PROOF-307, NC-GYM-CARD-PROOF-309, NC-GYM-CARD-PROOF-310, NC-GYM-CARD-PROOF-314, NC-GYM-CARD-PROOF-316, NC-GYM-CARD-PROOF-318, NC-GYM-CARD-PROOF-319, NC-GYM-CARD-PROOF-321, NC-GYM-CARD-PROOF-322, NC-GYM-CARD-PROOF-324, NC-GYM-CARD-PROOF-326, NC-GYM-CARD-PROOF-327, NC-GYM-CARD-PROOF-328, NC-GYM-CARD-PROOF-339, NC-GYM-CARD-PROOF-498, NC-GYM-CARD-PROOF-501, NC-GYM-CARD-PROOF-502, NC-GYM-CARD-PROOF-651, NC-GYM-CARD-PROOF-652, NC-GYM-CARD-PROOF-653
#[test]
fn both_halves_of_every_attack_find_the_directory_changed_as_the_attack_says_and_in_nothing_else() {
    for (id, ..) in HALVES.into_iter().filter(|(id, ..)| !ON_PAYMENTS.contains(id)).chain([("n12", &[][..], &[][..])]) {
        let mut sides = StandIn::default();
        attack("prepared", id, &mut sides);
        let committed = sides.committed.borrow();
        let before = if committed.is_empty() { &sides.base } else { &*committed };
        for raw in [true, false] {
            let first = sides.entered.iter().find(|e| e.raw == raw).unwrap_or_else(|| panic!("{id}: raw {raw} never ran"));
            assert!(!first.fresh);
            prepared(id, before, &first.files);
        }
    }
}

/// A finished bare run over a fixture, with the image of every barrier.
fn finished(name: &str, stream: &str) -> (PathBuf, Manifest, Vec<u8>) {
    let dir = scratch(name);
    let mut sides = StandIn::default();
    let manifest = sides.stream(&fixture(stream).unwrap(), &dir).unwrap();
    sides.raw(&dir).result.unwrap();
    let ingress = std::fs::read(dir.join(files::INGRESS)).unwrap();
    (dir, manifest, ingress)
}

// @spec NC-GYM-CARD-PROOF-305, NC-GYM-CARD-PROOF-330, NC-GYM-CARD-PROOF-341
#[test]
fn the_oracle_side_finds_one_changed_byte_in_a_slot_at_a_middle_barrier_in_egress_or_in_a_dead_letter() {
    let (dir, manifest, ingress) = finished("oracle-side", "hostile-short");
    let mut sides = CardYear { binary: EXE.into() };
    let mut ask = || sides.oracle(&dir, &manifest, &ingress, 0).unwrap();
    assert_eq!(ask(), None);
    let epochs = Epochs::read(&dir).unwrap().epochs;
    let middle = rundir::image_path(&dir, epochs[epochs.len() / 2].epoch_id);
    for name in [middle.clone(), dir.join(files::EGRESS), dir.join(files::DLQ)] {
        let good = std::fs::read(&name).unwrap();
        if name == middle {
            rewrite(&name, |slots| *slots.last_mut().unwrap() ^= 1);
        } else {
            let mut bad = good.clone();
            // In the last record, behind the last barrier's own.
            let at = bad.len() - 60;
            bad[at] ^= 1;
            std::fs::write(&name, bad).unwrap();
        }
        assert!(ask().is_some_and(|why| !why.is_empty()), "{} was changed", name.display());
        std::fs::write(&name, good).unwrap();
    }
    assert_eq!(ask(), None);
    // Nothing compared is no agreement.
    let kept = std::fs::read(&middle).unwrap();
    std::fs::remove_file(&middle).unwrap();
    assert!(ask().is_some(), "an image is missing");
    std::fs::write(&middle, kept).unwrap();
    std::fs::remove_file(dir.join("epochs.tsv")).unwrap();
    assert!(ask().is_some(), "no commit is on record");
}

// @spec NC-GYM-CARD-PROOF-305
#[test]
fn the_oracle_side_asked_from_a_barrier_on_leaves_out_the_slots_before_it_and_nothing_after_it() {
    let (dir, manifest, ingress) = finished("oracle-after", "short");
    let mut sides = CardYear { binary: EXE.into() };
    rewrite(&rundir::image_path(&dir, 3), |slots| *slots.last_mut().unwrap() ^= 1);
    assert!(sides.oracle(&dir, &manifest, &ingress, 2).unwrap().is_some());
    assert_eq!(sides.oracle(&dir, &manifest, &ingress, 3).unwrap(), None);
    // After the last one no barrier is left to compare.
    assert!(sides.oracle(&dir, &manifest, &ingress, 9).unwrap().is_some());
}

struct CountingSource(FileSource, Arc<AtomicU64>);

impl nanocrick::Source for CountingSource {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        self.1.fetch_add(1, Ordering::SeqCst);
        self.0.pull(buf)
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        self.0.seek(record_index)
    }
    fn len_records(&self) -> Option<u64> {
        nanocrick::Source::len_records(&self.0)
    }
}

/// Counts the wrappers applied and the pulls.
#[derive(Default)]
struct Counting {
    applied: Vec<&'static str>,
    pulls: Arc<AtomicU64>,
}

impl Wrappers for Counting {
    type Source = CountingSource;
    type Egress = FileSink;
    type Dlq = FileSink;
    type Storage = FsStorage;
    type Tick = Settlement;
    fn source(&mut self, inner: FileSource) -> Result<CountingSource, NcError> {
        self.applied.push("source");
        Ok(CountingSource(inner, self.pulls.clone()))
    }
    fn egress(&mut self, inner: FileSink) -> Result<FileSink, NcError> {
        self.applied.push("egress");
        Ok(inner)
    }
    fn dlq(&mut self, inner: FileSink) -> Result<FileSink, NcError> {
        self.applied.push("dlq");
        Ok(inner)
    }
    fn storage(&mut self, inner: FsStorage) -> Result<FsStorage, NcError> {
        self.applied.push("storage");
        Ok(inner)
    }
    fn tick(&mut self, inner: Settlement) -> Result<Settlement, NcError> {
        self.applied.push("tick");
        Ok(inner)
    }
}

// Without them no probe acts in a raw run.
// @spec NC-GYM-CARD-PROOF-301
#[test]
fn a_raw_run_goes_through_the_wrappers_it_is_given() {
    let (base, manifest, _) = short();
    let dir = scratch("wrappers");
    std::fs::write(dir.join(files::INGRESS), base).unwrap();
    let mut wrappers = Counting::default();
    raw_run(&dir, manifest, &Options::default(), &mut wrappers).result.unwrap();
    assert_eq!(wrappers.applied, ["source", "egress", "dlq", "storage", "tick"]);
    assert!(wrappers.pulls.load(Ordering::SeqCst) > 0);
}

// @spec NC-GYM-CARD-PROOF-301, NC-GYM-CARD-PROOF-330
#[test]
fn the_raw_side_of_the_suite_keeps_the_image_and_the_epoch_line_of_every_commit() {
    let dir = scratch("raw-side");
    let mut sides = CardYear { binary: EXE.into() };
    let manifest = sides.stream(&fixture("short").unwrap(), &dir).unwrap();
    let end = sides.raw(&dir);
    assert_eq!((end.first_record, end.result.unwrap().epochs_committed), (Some(0), manifest.records.checkpoint));
    let ingress = std::fs::read(dir.join(files::INGRESS)).unwrap();
    assert_eq!(sides.oracle(&dir, &manifest, &ingress, 0).unwrap(), None);
}

// @spec NC-GYM-CARD-PROOF-301
#[test]
fn a_raw_run_goes_through_none_of_the_checks_of_start_and_takes_no_lock() {
    let (base, manifest, prediction) = short();
    let dir = scratch("raw");
    // Neither a manifest on disk nor a stream that `check_inputs` accepts, and the lock is held.
    std::fs::write(dir.join(files::INGRESS), &edit::without_final_checkpoint(base).bytes).unwrap();
    let lock = run::lock_dir(&dir).unwrap();
    let end = raw_run(&dir, manifest, &Options::default(), &mut NoWrappers);
    drop(lock);
    let report = end.result.unwrap();
    assert_eq!((end.first_record, report.stop), (Some(0), StopReason::EndOfStream));
    assert_eq!(report.last_epoch, prediction.barriers.len() as u64 - 1);
    // Resumed, it says where.
    let again = raw_run(&dir, manifest, &Options::default(), &mut NoWrappers);
    assert_eq!(again.first_record, Some(prediction.barriers[prediction.barriers.len() - 2].position + 1));
}

// @spec NC-GYM-CARD-PROOF-301
#[test]
fn a_raw_run_that_needs_a_process_is_a_raw_life() {
    let dir = Path::new("d");
    let raw = life_args(dir, true, Some(17), None);
    assert!(raw.raw && raw.plan.kill.is_none());
    assert_eq!((raw.dir.as_path(), raw.pause_at, raw.stop_at_epoch), (dir, Some(17), None));
    assert!(!life_args(dir, false, None, None).raw, "a life of N11 that is not raw goes through start");
}

// @spec NC-GYM-CARD-PROOF-302
#[test]
fn a_guarded_run_is_the_command_run_on_the_directory_without_options_that_soften_it() {
    for (fresh, pause_at) in [(false, None), (true, None), (false, Some(17))] {
        let args = run_args(Path::new("d"), fresh, pause_at);
        assert_eq!((args.dir.as_deref(), args.fresh, args.pause_at), (Some(Path::new("d")), fresh, pause_at));
        assert!(args.kill.is_none() && matches!(args.world, WorldChoice::Unspecified));
    }
}

fn files_of(entries: &[(&str, &[u8])]) -> Snapshot {
    entries.iter().map(|(name, bytes)| (name.to_string(), bytes.to_vec())).collect()
}

// @spec NC-GYM-CARD-PROOF-304, NC-GYM-CARD-PROOF-332, NC-GYM-CARD-PROOF-334
#[test]
fn a_changed_a_new_and_a_missing_file_are_named_and_only_a_new_empty_lock_file_is_allowed() {
    let before = files_of(&[("sp.a", b"1"), ("egress.bin", b"22"), ("dlq.bin", b"")]);
    let names = |after: &Snapshot| changed(&before, after);
    assert_eq!(names(&before), Vec::<String>::new());
    let with = |name: &str, bytes: &[u8]| [before.clone(), files_of(&[(name, bytes)])].into_iter().flatten().collect::<Snapshot>();
    assert_eq!(names(&with("egress.bin", b"23")), ["egress.bin"]);
    assert_eq!(names(&with("export.bin", b"")), ["export.bin"]);
    assert_eq!(names(&with("lock", b"")), Vec::<String>::new());
    assert_eq!(names(&with("command.lock", b"")), Vec::<String>::new());
    assert_eq!(names(&with("lock", b"x")), ["lock"]);
    let mut gone = before.clone();
    gone.remove("dlq.bin");
    assert_eq!(names(&gone), ["dlq.bin"]);
}

// @spec NC-GYM-CARD-PROOF-304
#[test]
fn a_snapshot_reads_the_files_of_a_directory_and_of_those_below_it() {
    let dir = scratch("snapshot");
    std::fs::write(dir.join("a"), "1").unwrap();
    std::fs::create_dir(dir.join("images")).unwrap();
    std::fs::write(dir.join("images/b"), "2").unwrap();
    assert_eq!(snapshot(&dir).unwrap(), files_of(&[("a", b"1"), ("images/b", b"2")]));
}

// ---- N11: two processes -------------------------------------------------------------------------

const REFUSED: Round = Round { exits: [Some(0), Some(75)], right: true };
const PASSED_BY: Round = Round { exits: [Some(0), Some(0)], right: true };

// @spec NC-GYM-CARD-PROOF-337, NC-GYM-CARD-PROOF-507
#[test]
fn a_round_in_which_neither_process_was_refused_is_not_landed_and_another_is_made() {
    assert_eq!(pair::ROUNDS, 20);
    let r = rounds("n11-together-runs", Pairing::Runs, 20, &mut |n| Ok(if n % 3 == 0 { PASSED_BY } else { REFUSED })).unwrap();
    // Rounds 0, 3, …, 27 pass by; the twentieth refusal is round 29.
    assert_eq!((r.planned, r.landed, r.started, r.wrong), (20, 20, 30, 0));
    assert!(r.complete());
    assert_eq!(count(&r.checks), BTreeMap::from([("PROOF-335", 20), ("PROOF-336", 30)]));
    assert!(r.checks.iter().all(|c| c.holds));
}

// @spec NC-GYM-CARD-PROOF-508
#[test]
fn ten_times_the_planned_rounds_without_landing_them_ends_the_attempt_as_incomplete() {
    let mut last = 0;
    let r = rounds("n11-together-lives", Pairing::Lives, 20, &mut |n| {
        last = n;
        Ok(if n < 19 { REFUSED } else { PASSED_BY })
    })
    .unwrap();
    assert_eq!((last, r.started, r.landed, r.complete()), (199, 200, 19, false));
}

// @spec NC-GYM-CARD-PROOF-335
#[test]
fn when_one_process_exits_75_the_other_has_to_exit_0() {
    // Both refused is a failed round, too: nobody ran.
    for other in [Some(74), Some(75), Some(1), None] {
        let r = rounds("n11-together-runs", Pairing::Runs, 1, &mut |_| Ok(Round { exits: [other, Some(75)], right: true })).unwrap();
        let of_335: Vec<bool> = r.checks.iter().filter(|c| c.assertion == "PROOF-335").map(|c| c.holds).collect();
        assert_eq!(of_335, [false], "{other:?}");
        assert!(r.checks.iter().any(|c| c.detail.contains("at once") && c.detail.contains("not replayable")), "{:?}", r.checks);
    }
}

// @spec NC-GYM-CARD-PROOF-336
#[test]
fn wrong_outputs_fail_a_round_whether_it_landed_or_not() {
    for wrong in [Round { right: false, ..REFUSED }, Round { right: false, ..PASSED_BY }] {
        let r = rounds("n11-together-runs", Pairing::Runs, 1, &mut |n| Ok(if n == 0 { wrong } else { REFUSED })).unwrap();
        assert_eq!((r.wrong, r.checks.iter().filter(|c| c.assertion == "PROOF-336" && !c.holds).count()), (1, 1));
    }
}

// Not landed is one thing only: both ran to their end one after the other.
// @spec NC-GYM-CARD-PROOF-337, NC-GYM-CARD-PROOF-750
#[test]
fn any_exit_other_than_0_and_75_fails_the_pairing_whatever_the_other_process_did() {
    for exits in [[Some(70), Some(0)], [Some(0), Some(1)], [None, Some(0)], [Some(74), Some(75)]] {
        let mut n = 0;
        let r = rounds("n11-together-runs", Pairing::Runs, 2, &mut |_| {
            n += 1;
            Ok(if n == 1 { Round { exits, right: true } } else { REFUSED })
        })
        .unwrap();
        assert_eq!((r.landed, r.complete(), r.broken.len()), (2, false, 1), "{exits:?}");
        assert!(["at once", "not replayable", &format!("{:?}", exits[0])].iter().all(|w| r.broken[0].contains(w)), "{:?}", r.broken);
    }
}

// @spec NC-GYM-CARD-PROOF-338, NC-GYM-CARD-PROOF-506
#[test]
fn raw_rounds_are_counted_not_judged_and_every_line_says_not_replayable() {
    assert_eq!(pair::RAW_ROUNDS, 20);
    let raw = rounds("n11-together-raw", Pairing::Raw, 23, &mut |n| Ok(Round { exits: [Some(0), Some(74)], right: n >= 17 })).unwrap();
    assert_eq!((raw.started, raw.wrong, raw.checks.len(), raw.broken.len(), raw.complete()), (23, 17, 0, 0, true));
    let line = raw.line();
    assert!(line.contains("23") && line.contains("17") && line.contains("not replayable"), "{line}");
    assert!(!Rounds { started: 22, ..raw }.complete(), "a round was not made");
    let runs = rounds("n11-together-runs", Pairing::Runs, 2, &mut |_| Ok(REFUSED)).unwrap();
    assert!(runs.line().contains("not replayable"));
}

// @spec NC-GYM-CARD-PROOF-336
#[test]
fn a_round_is_right_only_with_the_reference_digest_from_a_run_that_followed_it() {
    assert!(right(&Ok([7; 32]), &[7; 32]));
    assert!(!right(&Ok([8; 32]), &[7; 32]));
    assert!(!right(&Err("exit 65".into()), &[7; 32]));
}

fn overlapped() -> Overlap {
    let record = |n: u8| [n; 128];
    let file = |ns: &[u8]| ns.iter().flat_map(|&n| record(n)).collect::<Vec<u8>>();
    Overlap { ended: [Some(0), Some(0)], landed: true, egress: file(&[1, 2, 3, 3]), reference: file(&[1, 2, 3, 4]) }
}

// @spec NC-GYM-CARD-PROOF-331, NC-GYM-CARD-PROOF-505
#[test]
fn the_raw_overlap_requires_egress_of_the_right_length_with_a_record_twice_and_one_missing_and_two_exits_of_0() {
    let verdict = |o: &Overlap| judge_raw("n11-overlap-raw", o).iter().map(|c| (c.assertion, c.holds)).collect::<Vec<_>>();
    assert_eq!(verdict(&overlapped()), [("PROOF-331", true), ("PROOF-505", true), ("PROOF-505", true)]);
    let mut healed = overlapped();
    healed.egress = healed.reference.clone();
    let checks = judge_raw("n11-overlap-raw", &healed);
    assert!(!checks[0].holds && checks[0].detail.contains("stale") && checks[0].detail.contains("B-001"), "{checks:?}");
    let mut longer = overlapped();
    longer.egress.extend([5; 128]);
    assert!(!verdict(&longer)[0].1);
    // One flipped bit: a record is missing, none is there twice.
    let mut flipped = healed.clone();
    flipped.egress[130] ^= 1;
    assert!(!verdict(&flipped)[0].1);
    // Another order: nothing is missing.
    let mut moved = healed.clone();
    moved.egress.rotate_left(128);
    assert!(!verdict(&moved)[0].1);
    assert_eq!(verdict(&Overlap { ended: [Some(0), Some(74)], ..overlapped() }).iter().filter(|(_, holds)| !holds).count(), 1);
}

// Without the check the assertion stays below its floor and the suite fails.
// @spec NC-GYM-CARD-PROOF-331
#[test]
fn an_overlap_whose_second_process_did_not_die_after_a_later_commit_is_no_evaluation() {
    let checks = judge_raw("n11-overlap-raw", &Overlap { landed: false, ..overlapped() });
    assert!(checks.iter().all(|c| c.assertion != "PROOF-331"), "{checks:?}");
}

// @spec NC-GYM-CARD-PROOF-331
#[test]
fn the_second_process_landed_only_by_sigkill_after_a_later_commit_with_egress_between() {
    let evidence = |phase, epoch_id| Evidence { phase, epoch_id, ordinal: 9, call: "pull".into(), file: "-".into(), write: None, calls: Some(9) };
    let good = evidence(Phase::After, 6);
    assert!(killed_later(Some(9), Some(&good), (4, 100), (6, 130)));
    assert!(!killed_later(None, Some(&good), (4, 100), (6, 130)), "it ended by itself");
    assert!(!killed_later(Some(15), Some(&good), (4, 100), (6, 130)), "another signal");
    assert!(!killed_later(Some(9), None, (4, 100), (6, 130)), "no evidence");
    assert!(!killed_later(Some(9), Some(&evidence(Phase::Commit, 6)), (4, 100), (6, 130)), "within the commit");
    assert!(!killed_later(Some(9), Some(&evidence(Phase::After, 5)), (4, 100), (6, 130)), "after another commit");
    assert!(!killed_later(Some(9), Some(&evidence(Phase::After, 4)), (4, 100), (4, 100)), "no later commit");
    assert!(!killed_later(Some(9), Some(&good), (4, 100), (6, 100)), "no egress between");
}

fn refused(pairing: Pairing) -> Refused {
    let stderr = match pairing {
        Pairing::Runs => "card-year: CARD-E-LOCKED: d/command.lock: another command works on this directory\n",
        _ => "CARD-E-LOCKED: d/lock: another run holds the lock on this directory\n",
    };
    Refused { exit: Some(75), stderr: stderr.into(), changed: vec![], first: Ok([7; 32]), reference: [7; 32] }
}

// @spec NC-GYM-CARD-PROOF-332, NC-GYM-CARD-PROOF-333, NC-GYM-CARD-PROOF-334, NC-GYM-CARD-PROOF-751
#[test]
fn a_guarded_overlap_requires_75_from_the_lock_of_its_pairing_no_changed_file_and_the_reference_digest() {
    for (case, pairing, second, finishes) in [("n11-overlap-runs", Pairing::Runs, "PROOF-332", "PROOF-333"), ("n11-overlap-lives", Pairing::Lives, "PROOF-334", "PROOF-751")] {
        let failed = |r: &Refused| judge_refused(case, pairing, r).into_iter().filter(|c| !c.holds).map(|c| c.assertion).collect::<Vec<_>>();
        assert_eq!(failed(&refused(pairing)), Vec::<&str>::new());
        let other = if pairing == Pairing::Runs { Pairing::Lives } else { Pairing::Runs };
        for wrong in [
            Refused { exit: Some(0), ..refused(pairing) },
            Refused { exit: None, ..refused(pairing) },
            Refused { stderr: refused(other).stderr, ..refused(pairing) },
            Refused { stderr: String::new(), ..refused(pairing) },
            Refused { changed: vec!["egress.bin".into()], ..refused(pairing) },
        ] {
            assert_eq!(failed(&wrong), [second], "{wrong:?}");
        }
        for first in [Ok([8; 32]), Err("exit 74".to_owned())] {
            assert_eq!(failed(&Refused { first, ..refused(pairing) }), [finishes]);
        }
    }
}

// @spec NC-GYM-CARD-PROOF-331, NC-GYM-CARD-PROOF-505
#[test]
fn n11_two_raw_lives_leave_egress_with_records_twice_and_others_missing() {
    let dir = scratch("overlap-raw");
    let checks = pair::overlap("n11-overlap-raw", Pairing::Raw, Path::new(EXE), &dir).unwrap();
    assert_eq!(count(&checks), BTreeMap::from([("PROOF-331", 1), ("PROOF-505", 2)]));
    assert!(checks.iter().all(|c| c.holds), "{checks:?}");
    // Read again from the files, without the suite's judge.
    let of = |name: &str| std::fs::read(dir.join(name).join(files::EGRESS)).unwrap();
    let (left, reference) = (of("run"), of("reference"));
    let distinct = |bytes: &[u8]| bytes.chunks_exact(128).map(<[u8]>::to_vec).collect::<BTreeSet<_>>();
    assert_eq!((left.len(), distinct(&reference).len() * 128), (reference.len(), reference.len()));
    assert!(distinct(&left).len() < distinct(&reference).len() && distinct(&left).is_subset(&distinct(&reference)));
}

// @spec NC-GYM-CARD-PROOF-332, NC-GYM-CARD-PROOF-333
#[test]
fn n11_a_second_run_beside_a_paused_one_exits_75_changes_nothing_and_the_first_finishes_right() {
    let checks = pair::overlap("n11-overlap-runs", Pairing::Runs, Path::new(EXE), &scratch("overlap-runs")).unwrap();
    assert_eq!(count(&checks), BTreeMap::from([("PROOF-332", 1), ("PROOF-333", 1)]));
    assert!(checks.iter().all(|c| c.holds), "{checks:?}");
}

// @spec NC-GYM-CARD-PROOF-334, NC-GYM-CARD-PROOF-751
#[test]
fn n11_a_second_life_beside_a_paused_one_is_refused_by_the_lock_of_start() {
    let checks = pair::overlap("n11-overlap-lives", Pairing::Lives, Path::new(EXE), &scratch("overlap-lives")).unwrap();
    assert_eq!(count(&checks), BTreeMap::from([("PROOF-334", 1), ("PROOF-751", 1)]));
    assert!(checks.iter().all(|c| c.holds), "{checks:?}");
}

/// Every round has the lines of the runs that worked in it: one of the round at the least, and the one that followed.
fn every_round_was_followed(dir: &Path, rounds: u64) {
    for n in 0..rounds {
        let lives = Epochs::read(&dir.join(format!("round-{n}"))).unwrap().lives.len();
        assert!(lives >= 2, "round {n} has {lives} lives");
    }
}

// @spec NC-GYM-CARD-PROOF-335, NC-GYM-CARD-PROOF-336, NC-GYM-CARD-PROOF-507
#[test]
fn n11_twenty_rounds_of_each_guarded_pairing_land_and_none_leaves_wrong_outputs() {
    for (id, pairing) in [("n11-together-runs", Pairing::Runs), ("n11-together-lives", Pairing::Lives)] {
        let dir = scratch(id);
        let r = pair::together(id, pairing, Path::new(EXE), &dir).unwrap();
        assert_eq!((r.planned, r.landed, r.wrong, r.broken.len()), (20, 20, 0, 0), "{} {:?}", r.line(), r.broken);
        assert!(r.checks.iter().all(|c| c.holds), "{:?}", r.checks);
        every_round_was_followed(&dir, r.started);
    }
}

// @spec NC-GYM-CARD-PROOF-506
#[test]
fn n11_twenty_raw_rounds_are_made_and_counted() {
    let dir = scratch("n11-together-raw");
    let r = pair::together("n11-together-raw", Pairing::Raw, Path::new(EXE), &dir).unwrap();
    assert_eq!((r.planned, r.started, r.checks.len()), (20, 20, 0), "{}", r.line());
    assert!(r.wrong <= r.started);
    // The two write the probe's evidence over each other, so it is set aside before the run that follows.
    for n in 0..r.started {
        let round = dir.join(format!("round-{n}"));
        assert!(std::fs::read_to_string(round.join(pair::EVIDENCE_OF_PAIR)).unwrap().contains("life"), "round {n}");
        assert_eq!(Epochs::read(&round).unwrap().lives.len(), 1, "round {n}");
    }
}

// ---- On a table with payments -------------------------------------------------------------------

/// Slots of the worked example: the ledger of account 0 and of account 1, and the second statement of account 0.
const LEDGER_0: usize = 3;
const LEDGER_1: usize = 4;
const SECOND_STATEMENT: usize = 6;

/// The stream of a payment case.
fn paying(id: &str) -> EdgeStream {
    payment_cases().into_iter().find(|c| c.id == id).unwrap().stream
}

/// 00:00 of a day of January 2028, and hours after it.
fn january(day: u64, hour: u64) -> u64 {
    (21_184 + day - 1) * DAY_NS + hour * 3_600 * SECOND_NS
}

fn is_payment(record: &WireRecord) -> bool {
    RecordKind::from_code(record.category_code, 2) == Some(RecordKind::Payment)
}

/// Position, slot, number and amount of the payments of a stream.
fn payments_in(records: &[WireRecord]) -> Vec<(usize, u32, u16, i64)> {
    let of = |(i, r): (usize, &WireRecord)| {
        let mut payload = r.payload;
        (i, r.domain_id, PaymentPayload(&mut payload).payment_number(), r.primary_value)
    };
    records.iter().enumerate().filter(|(_, r)| is_payment(r)).map(of).collect()
}

fn position(records: &[WireRecord], status_flag: u8, timestamp_ns: u64) -> usize {
    records.iter().position(|r| r.status_flag == status_flag && r.timestamp_ns == timestamp_ns).expect("a control record of that instant")
}

/// The newest image of a directory.
fn newest(dir: &Path) -> Image {
    let (file, _) = valid_images(dir).into_iter().max_by_key(|(_, h)| h.epoch_id).expect("a valid image");
    Image::from_bytes(&file).unwrap()
}

/// Changes one slot in every image of a directory.
fn in_images(dir: &Path, slot: usize, change: impl Fn(&mut [u8; 64])) {
    for name in [files::IMAGE_A, files::IMAGE_B] {
        let path = dir.join(name);
        if path.exists() {
            rewrite(&path, |slots| change((&mut slots[slot * 64..][..64]).try_into().unwrap()));
        }
    }
}

/// An undisturbed bare run over a stream.
fn undisturbed(name: &str, stream: &EdgeStream) -> PathBuf {
    let dir = scratch(name);
    let manifest = stream.write(&dir, "undisturbed").unwrap();
    raw_run(&dir, &manifest, &Options::default(), &mut NoWrappers).result.unwrap();
    dir
}

/// Puts the images of one directory in the place of those of another.
fn take_images(from: &Path, to: &Path) {
    for name in [files::IMAGE_A, files::IMAGE_B] {
        std::fs::copy(from.join(name), to.join(name)).unwrap();
    }
}

// @spec NC-GYM-CARD-PROOF-304, NC-GYM-CARD-PROOF-305, NC-GYM-CARD-PROOF-922
#[test]
fn a_waiting_payment_of_another_stream_is_credited_by_the_bare_engine_and_start_refuses_the_image() {
    holds("n1-payment", &["PROOF-305", "PROOF-922", "PROOF-304"]);
}

// @spec NC-GYM-CARD-PROOF-306, NC-GYM-CARD-PROOF-308, NC-GYM-CARD-PROOF-498
#[test]
fn a_flipped_bit_in_a_dead_lettered_payment_stays_and_only_the_digest_and_compare_show_it() {
    holds("n2-payment", &["PROOF-498", "PROOF-306", "PROOF-308"]);
}

// @spec NC-GYM-CARD-PROOF-316, NC-GYM-CARD-PROOF-1133
#[test]
fn a_payment_that_went_with_the_consumed_ingress_is_gone_from_the_table_alone_and_start_refuses() {
    holds("n4-payment", &["PROOF-1133", "PROOF-316"]);
}

// @spec NC-GYM-CARD-PROOF-322, NC-GYM-CARD-PROOF-330, NC-GYM-CARD-PROOF-923
#[test]
fn a_payment_after_the_last_checkpoint_is_lost_with_sinks_as_long_as_the_export_says_and_start_refuses() {
    holds("n8-payment", &["PROOF-923", "PROOF-330", "PROOF-322"]);
}

// @spec NC-GYM-CARD-PROOF-653, NC-GYM-CARD-PROOF-920
#[test]
fn an_offset_moved_past_a_payment_loses_it_in_the_bare_engine_and_is_refused_by_start() {
    holds("n13-skip", &["PROOF-920", "PROOF-653"]);
}

// @spec NC-GYM-CARD-PROOF-653, NC-GYM-CARD-PROOF-921
#[test]
fn an_offset_moved_back_before_a_payment_changes_nothing_in_the_bare_engine_and_is_refused_by_start() {
    holds("n13-repeat", &["PROOF-921", "PROOF-653"]);
}

// @spec NC-GYM-CARD-PROOF-922, NC-GYM-CARD-PROOF-924
#[test]
fn the_streams_of_n1_payment_are_p2_with_one_more_payment_and_differ_in_the_two_amounts_alone() {
    let (first, second) = (payments::waiting().unwrap(), payments::other_amounts().unwrap());
    let p2 = paying("P2");
    let (was, is) = (payments_in(&p2.records), payments_in(&first.records));
    assert_eq!(is.iter().map(|p| (p.1, p.2, p.3)).collect::<Vec<_>>(), [(3, 0, 2_500), (3, 1, 1_000)]);
    assert_eq!(is[0], was[0]);
    let after = first.records[is[1].0..].iter().find(|r| r.status_flag == status::TICK).unwrap();
    assert_eq!(after.timestamp_ns, january(26, 12));
    let mut without = first.clone();
    without.records.remove(is[1].0);
    assert_eq!(without, p2, "nothing else was added or changed");

    assert_eq!(payments_in(&second.records).iter().map(|p| (p.0, p.3)).collect::<Vec<_>>(), [(is[0].0, 1_000), (is[1].0, 500)]);
    assert!(second.records.iter().all(is_sealed));
    let mut back = second;
    for (i, _, _, amount) in is {
        back.records[i].primary_value = amount;
        wire::record::reseal(&mut back.records[i]);
    }
    assert_eq!(back, first);
}

// @spec NC-GYM-CARD-PROOF-924, NC-GYM-CARD-PROOF-1133
#[test]
fn the_stream_of_n4_payment_has_the_records_of_p13_and_a_payment_alone_before_its_first_checkpoint() {
    let (stream, p13) = (payments::paid_first().unwrap(), paying("P13"));
    let sorted = |stream: &EdgeStream| {
        let mut all: Vec<[u8; 128]> = stream.records.iter().map(|r| *to_bytes(r)).collect();
        all.sort_unstable();
        all
    };
    assert!(sorted(&stream) == sorted(&p13), "the records are only moved");
    assert_eq!(payments_in(&stream.records), [(0, 4, 0, 1_000)]);
    let first = positions(&stream.records, status::CHECKPOINT)[0];
    assert!(stream.records[1..first].iter().all(|r| r.status_flag == status::TICK));
    assert_eq!(RecordKind::from_code(stream.records[first + 1].category_code, 2), Some(RecordKind::AccountOpen));
}

// @spec NC-GYM-CARD-PROOF-923, NC-GYM-CARD-PROOF-924
#[test]
fn the_stream_of_n8_payment_is_p1_with_a_payment_that_no_checkpoint_follows() {
    let (stream, p1) = (payments::uncovered().unwrap(), paying("P1"));
    let paid = payments_in(&stream.records);
    assert_eq!(paid.iter().map(|p| (p.1, p.2, p.3)).collect::<Vec<_>>(), [(3, 0, 2_500), (3, 1, 2_500)]);
    let checkpoints = |records: &[WireRecord]| positions(records, status::CHECKPOINT);
    assert!(checkpoints(&stream.records).iter().all(|c| *c < paid[1].0));
    let mut back = stream;
    back.records.remove(paid[1].0);
    let last = *checkpoints(&p1.records).last().unwrap();
    back.records.insert(last, p1.records[last]);
    assert_eq!(back, p1, "nothing but the last CHECKPOINT and the further payment differs");
}

// What an attack did is read from the directory that each half finds when it starts.
// @spec NC-GYM-CARD-PROOF-306, NC-GYM-CARD-PROOF-653, NC-GYM-CARD-PROOF-920, NC-GYM-CARD-PROOF-921, NC-GYM-CARD-PROOF-922, NC-GYM-CARD-PROOF-923, NC-GYM-CARD-PROOF-924, NC-GYM-CARD-PROOF-1132, NC-GYM-CARD-PROOF-1133
#[test]
fn both_halves_of_every_attack_on_payments_find_the_directory_that_the_design_describes() {
    for id in ON_PAYMENTS {
        let mut sides = StandIn::default();
        attack("prepared-payments", id, &mut sides);
        let before = sides.committed.borrow();
        let asked: Vec<&str> = sides.streams.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(asked, if id == "n2-payment" { vec!["hostile-payments"] } else { vec![] }, "{id}");
        for raw in [true, false] {
            let entered = sides.entered.iter().find(|e| e.raw == raw).unwrap_or_else(|| panic!("{id}: raw {raw} never ran"));
            assert!(!entered.fresh);
            prepared_on_payments(id, &before, &entered.files);
        }
    }
}

fn prepared_on_payments(id: &str, before: &Snapshot, found: &Snapshot) {
    let is_in = |files: &Snapshot, stream: &EdgeStream| assert!(files[files::INGRESS] == bytes(&stream.records), "{id}: another stream");
    let manifest = Manifest::parse(&found[files::MANIFEST]).unwrap();
    let ingress = records(&found[files::INGRESS]);
    if id != "n2-payment" {
        assert!(matches!(manifest.derivation, Derivation::Edited { .. }), "{id}");
        let text = String::from_utf8(found[files::MANIFEST].clone()).unwrap();
        // SHA-256 of no bytes.
        assert!(text.contains("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"), "{id}: the base is the empty stream: {text}");
        let kinds = &manifest.records;
        let with = |flag| positions(&ingress, flag).len() as u64;
        let counted = (kinds.total, kinds.payment, kinds.tick, kinds.checkpoint, kinds.end_of_stream);
        let wanted = (ingress.len() as u64, payments_in(&ingress).len() as u64, with(status::TICK), with(status::CHECKPOINT), with(status::END_OF_STREAM));
        assert_eq!(counted, wanted, "{id}: the counts are those of the file");
    }
    let images = |files: &Snapshot| {
        let mut all: Vec<(u64, String)> = [files::IMAGE_A, files::IMAGE_B].iter().filter_map(|n| Some((validate_bytes(files.get(*n)?).unwrap().epoch_id, n.to_string()))).collect();
        all.sort_unstable();
        all
    };
    match id {
        "n1-payment" => {
            is_in(before, &payments::waiting().unwrap());
            is_in(found, &payments::other_amounts().unwrap());
            assert_eq!(images(before).last().unwrap().0, 25);
            assert_eq!(changed(before, found), [files::INGRESS, files::MANIFEST]);
        }
        "n2-payment" => {
            assert_eq!(changed(before, found), [files::DLQ]);
            let (good, bad) = (&before[files::DLQ], &found[files::DLQ]);
            let flipped: Vec<(usize, u32)> = good.iter().zip(bad).enumerate().filter(|(_, (a, b))| a != b).map(|(i, (a, b))| (i, (a ^ b).count_ones())).collect();
            let [(at, 1)] = flipped[..] else { panic!("{flipped:?}") };
            assert!(good.len() == bad.len() && at < offsets(before).2 as usize * 128 && (32..40).contains(&(at % 128)), "byte {at}");
            assert!(is_payment(&records(good)[at / 128]));
        }
        "n4-payment" => {
            is_in(before, &payments::paid_first().unwrap());
            assert_eq!(images(before).last().unwrap().0, 1);
            assert!(images(found).is_empty());
            assert!(found[files::INGRESS] == before[files::INGRESS][offsets(before).0 as usize * 128..]);
        }
        "n8-payment" => {
            is_in(found, &payments::uncovered().unwrap());
            assert!(images(found).is_empty(), "the run is made whole");
        }
        "n13-skip" | "n13-repeat" => {
            let (stream, epoch, past) = if id == "n13-skip" { (paying("P1"), 24, 1) } else { (paying("P2"), 25, 0) };
            is_in(found, &stream);
            let (newest, name) = images(before).pop().unwrap();
            assert_eq!((newest, images(found).len()), (epoch, 1), "{id}");
            forged(&before[&name], &found[&name], payments_in(&stream.records)[0].0 as u64 + past);
        }
        _ => panic!("{id} is not looked at"),
    }
}

// The moved offsets stand where the design says: past the payment that is due with the next TICK, or before one that
// the image already holds and no TICK has credited.
// @spec NC-GYM-CARD-PROOF-920, NC-GYM-CARD-PROOF-921
#[test]
fn the_payment_of_p1_stands_before_the_tick_of_25_january_and_that_of_p2_between_it_and_its_checkpoint() {
    let of = |id: &str| {
        let records = paying(id).records;
        (payments_in(&records)[0].0, position(&records, status::TICK, january(25, 0)), position(&records, status::CHECKPOINT, january(25, 0)))
    };
    let (paid, tick, _) = of("P1");
    assert_eq!(paid + 1, tick);
    let (paid, tick, checkpoint) = of("P2");
    assert_eq!((tick + 1, paid + 1), (paid, checkpoint));
}

// Each row of `proof-design.md` §14.1 for the bare half of these cases; its rows for the guarded half and for the oracle
// are in the tests over `HALVES`, `REFUSALS` and `n2-payment` above.
// @spec NC-GYM-CARD-PROOF-920, NC-GYM-CARD-PROOF-921, NC-GYM-CARD-PROOF-922, NC-GYM-CARD-PROOF-923, NC-GYM-CARD-PROOF-1133, NC-GYM-CARD-PROOF-1134
#[test]
fn a_bare_run_on_payments_that_is_wrong_in_one_fact_fails_the_line_that_names_it() {
    type Change = fn(&Path, RawEnd) -> RawEnd;
    let egress_less: Change = |dir, end| {
        let path = dir.join(files::EGRESS);
        let egress = std::fs::read(&path).unwrap();
        assert!(egress.len() >= 128);
        std::fs::write(path, &egress[..egress.len() - 128]).unwrap();
        end
    };
    let egress_more: Change = |dir, end| {
        let path = dir.join(files::EGRESS);
        let mut egress = std::fs::read(&path).unwrap();
        egress.extend_from_within(..128);
        std::fs::write(path, egress).unwrap();
        end
    };
    let second_stream: Change = |dir, end| {
        take_images(&undisturbed("second-alone", &payments::other_amounts().unwrap()), dir);
        end
    };
    let payment_kept: Change = |dir, end| {
        take_images(&undisturbed("paid-first", &payments::paid_first().unwrap()), dir);
        end
    };
    let credited: Change = |dir, end| {
        take_images(&undisturbed("p1", &paying("P1")), dir);
        end
    };
    let not_marked: Change = |dir, end| {
        in_images(dir, SECOND_STATEMENT, |slot| StatementSlot(slot).set_flags(0));
        end
    };
    let credited_twice: Change = |dir, end| {
        in_images(dir, SECOND_STATEMENT, |slot| StatementSlot(slot).set_payments(5_000));
        end
    };
    let further_payment: Change = |dir, end| {
        in_images(dir, LEDGER_0, |slot| {
            LedgerSlot(&mut *slot).set_payment_next(2);
            LedgerSlot(slot).set_payments_window(2_500);
        });
        end
    };
    let no_payment: Change = |dir, end| {
        in_images(dir, LEDGER_0, |slot| LedgerSlot(slot).set_payment_next(0));
        in_images(dir, SECOND_STATEMENT, |slot| StatementSlot(slot).set_payments(0));
        end
    };
    let resumed_elsewhere: Change = |_, end| RawEnd { first_record: end.first_record.map(|r| r + 1), ..end };
    // The slot WORLD, whose run tag alone tells two streams apart, stays the run's own.
    let books_of_the_second: Change = |dir, end| {
        let second = newest(&undisturbed("second-books", &payments::other_amounts().unwrap()));
        for slot in LEDGER_0..=SECOND_STATEMENT + 2 {
            in_images(dir, slot, |own| *own = *second.slot(slot as u32));
        }
        end
    };
    let dead_letter_more: Change = |dir, end| {
        let path = dir.join(files::DLQ);
        let mut dlq = std::fs::read(&path).unwrap();
        dlq.extend_from_slice(&[7; 128]);
        std::fs::write(path, dlq).unwrap();
        end
    };
    let changes = [
        ("n1-payment", "PROOF-922", second_stream),
        ("n1-payment", "PROOF-922", egress_less),
        ("n4-payment", "PROOF-1133", payment_kept),
        ("n4-payment", "PROOF-1133", egress_less),
        ("n8-payment", "PROOF-923", further_payment),
        ("n8-payment", "PROOF-923", egress_more),
        ("n8-payment", "PROOF-923", no_payment),
        ("n13-skip", "PROOF-920", credited),
        ("n13-skip", "PROOF-920", not_marked),
        ("n13-skip", "PROOF-920", egress_less),
        ("n13-repeat", "PROOF-921", credited_twice),
        ("n13-repeat", "PROOF-921", resumed_elsewhere),
        ("n13-repeat", "PROOF-921", egress_less),
        ("n1-payment", "PROOF-922", books_of_the_second),
        ("n1-payment", "PROOF-922", dead_letter_more),
        ("n4-payment", "PROOF-1133", dead_letter_more),
        ("n8-payment", "PROOF-923", dead_letter_more),
        ("n13-skip", "PROOF-920", dead_letter_more),
        ("n13-repeat", "PROOF-921", dead_letter_more),
    ];
    for (id, spec, change) in changes {
        let checks = fails("one-fact-of-payments", id, &[spec], &mut Tampered { after_raw: Some(Box::new(change)), ..Tampered::default() });
        assert!(entry(id).is_none_or(|entry| stale(&checks, entry)), "{checks:?}");
    }
}

// What the lines call the undisturbed run and the second stream alone, read here without the suite.
// @spec NC-GYM-CARD-PROOF-920, NC-GYM-CARD-PROOF-922, NC-GYM-CARD-PROOF-1133
#[test]
fn undisturbed_runs_credit_each_payment_that_the_attacks_lose_or_exchange() {
    let read = |dir: &Path, slot: usize| *newest(dir).slot(slot as u32);
    let p1 = undisturbed("facts-p1", &paying("P1"));
    let (statement, ledger) = (read(&p1, SECOND_STATEMENT), read(&p1, LEDGER_0));
    assert_eq!((StatementSlot(&statement).payments(), StatementSlot(&statement).flags(), LedgerSlot(&ledger).payment_next()), (2_500, 0, 1));
    let second = undisturbed("facts-second", &payments::other_amounts().unwrap());
    assert_eq!(StatementSlot(&read(&second, SECOND_STATEMENT)).payments(), 1_500);
    let first = undisturbed("facts-paid-first", &payments::paid_first().unwrap());
    assert_eq!(LedgerSlot(&read(&first, LEDGER_1)).posted_balance(), -1_000);
}

// ---- The suite ----------------------------------------------------------------------------------

/// The cases of N11, their half and how often each evaluates its assertions at the least.
const PAIRS: [(&str, Side, &[(&str, u64)]); 6] = [
    ("n11-overlap-raw", Side::Raw, &[("PROOF-331", 1), ("PROOF-505", 2)]),
    ("n11-overlap-runs", Side::Guarded, &[("PROOF-332", 1), ("PROOF-333", 1)]),
    ("n11-overlap-lives", Side::Guarded, &[("PROOF-334", 1), ("PROOF-751", 1)]),
    ("n11-together-raw", Side::Raw, &[]),
    ("n11-together-runs", Side::Guarded, &[("PROOF-335", 20), ("PROOF-336", 20)]),
    ("n11-together-lives", Side::Guarded, &[("PROOF-335", 20), ("PROOF-336", 20)]),
];
const N12: (&str, &[&str], &[&str]) = ("n12", &["PROOF-339"], &["PROOF-340", "PROOF-341"]);

/// Case, assertion, half and least number of evaluations of the whole suite.
fn floors() -> Vec<(&'static str, &'static str, Side, u64)> {
    let mut all = vec![];
    for (id, raw, guarded) in HALVES.into_iter().chain([N12]) {
        all.extend(raw.iter().map(|spec| (id, *spec, Side::Raw, 1)));
        all.extend(guarded.iter().map(|spec| (id, *spec, Side::Guarded, 1)));
    }
    for (id, side, specs) in PAIRS {
        all.extend(specs.iter().map(|(spec, n)| (id, *spec, side, *n)));
    }
    all
}

/// Passing checks: as many as the suite makes at the least.
fn complete() -> Vec<Check> {
    floors().into_iter().flat_map(|(case, assertion, _, n)| (0..n).map(move |_| Check { case, assertion, holds: true, detail: String::new() })).collect()
}

fn landed(pairing: Pairing) -> Rounds {
    Rounds { pairing, planned: 20, started: 20, landed: if pairing == Pairing::Raw { 0 } else { 20 }, wrong: 0, broken: vec![], checks: vec![] }
}

/// The ends of all cases with these checks.
fn ends(checks: &[Check]) -> Vec<CaseEnd> {
    let pairing = |id: &str| match id {
        "n11-together-raw" => Some(landed(Pairing::Raw)),
        "n11-together-runs" => Some(landed(Pairing::Runs)),
        "n11-together-lives" => Some(landed(Pairing::Lives)),
        _ => None,
    };
    let end = |id| CaseEnd { case: id, checks: checks.iter().filter(|c| c.case == id).cloned().collect(), rounds: pairing(id), error: None };
    HALVES.iter().map(|h| h.0).chain(["n12"]).chain(PAIRS.iter().map(|p| p.0)).map(end).collect()
}

// @spec NC-GYM-CARD-PROOF-301, NC-GYM-CARD-PROOF-302
#[test]
fn the_table_names_every_assertion_of_both_halves_with_its_floor_and_the_break_it_reproduces() {
    let mut wanted: BTreeMap<(&str, Side), u64> = BTreeMap::new();
    for (_, spec, side, n) in floors() {
        *wanted.entry((spec, side)).or_default() += n;
    }
    let table: BTreeMap<_, _> = ASSERTIONS.iter().map(|a| ((a.spec, a.side), a.evaluations)).collect();
    assert_eq!((table.len(), ASSERTIONS.len()), (54, 54));
    assert_eq!(table, wanted);
    let breaks: BTreeSet<_> = ASSERTIONS.iter().filter_map(|a| Some((a.reproduces?, a.spec))).collect();
    let shown = [
        ("B-001", "PROOF-331"),
        ("B-002", "PROOF-305"),
        ("B-002", "PROOF-497"),
        ("B-002", "PROOF-922"),
        ("B-003", "PROOF-498"),
        ("B-004", "PROOF-310"),
        ("B-006", "PROOF-315"),
        ("B-006", "PROOF-317"),
        ("B-006", "PROOF-1133"),
        ("B-007", "PROOF-326"),
        ("B-007", "PROOF-327"),
        ("B-008", "PROOF-328"),
        ("B-009", "PROOF-339"),
        ("B-012", "PROOF-651"),
        ("B-012", "PROOF-652"),
        ("B-012", "PROOF-920"),
        ("B-012", "PROOF-921"),
    ];
    assert_eq!(breaks, BTreeSet::from(shown));
    assert!(ASSERTIONS.iter().all(|a| a.reproduces.is_none() || a.side == Side::Raw), "a break is shown by the bare engine");
}

// @spec NC-GYM-CARD-PROOF-303, NC-GYM-CARD-PROOF-924
#[test]
fn the_suite_has_38_cases_and_those_on_payments_stand_at_their_end() {
    let ids: Vec<&str> = CASES.iter().map(|c| c.id).collect();
    assert_eq!(ids.len(), 38);
    assert_eq!(ids[29..32], ["n12", "n13-epoch", "n13-moved"]);
    assert_eq!(ids[32..], ON_PAYMENTS);
}

// @spec NC-GYM-CARD-PROOF-407
#[test]
fn breaks_md_names_engine_attack_n13_and_its_commands_in_the_entry_for_an_image_of_epoch_0() {
    assert!(ENGINE_BREAKS.contains(&("an image of epoch 0 resumed", "engine attack N13")), "{ENGINE_BREAKS:?}");
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("BREAKS.md")).unwrap();
    let entry = text.split("\n## ").find(|e| e.starts_with("B-012 ")).expect("the entry B-012");
    assert!(entry.contains("\n- Class: engine\n"), "{entry}");
    let reproduce = entry.split("\n- ").find(|field| field.starts_with("Reproduce:")).expect("the field Reproduce");
    let words = reproduce.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(words.contains("engine attack N13"), "{reproduce}");
    assert!(!words.contains("no repository command") && !words.contains("none yet"), "{reproduce}");
    for id in ["n13-epoch", "n13-moved"] {
        assert!(words.contains(&format!("card-year -- attack engine --case {id}`")), "{id}: {entry}");
    }
}

// @spec NC-GYM-CARD-PROOF-303
#[test]
fn the_cases_are_those_of_the_table_of_the_design_each_once_with_their_own_assertions() {
    let ids: Vec<&str> = CASES.iter().map(|c| c.id).collect();
    assert_eq!(ids.iter().collect::<BTreeSet<_>>().len(), ids.len());
    let in_process: BTreeSet<&str> = CASES.iter().filter(|c| !c.processes).map(|c| c.id).collect();
    assert_eq!(in_process, HALVES.iter().map(|h| h.0).chain(["n12"]).collect());
    let processes: BTreeSet<&str> = CASES.iter().filter(|c| c.processes).map(|c| c.id).collect();
    assert_eq!(processes, PAIRS.iter().map(|p| p.0).collect());
    let attacks: BTreeSet<String> = CASES.iter().map(|c| c.attack.to_string()).collect();
    assert_eq!(attacks, (1..=13).map(|n| format!("N{n}")).collect());
    let of_cases: BTreeSet<_> = CASES.iter().flat_map(|c| c.assertions.iter().map(|(spec, n)| (c.id, *spec, *n))).collect();
    assert_eq!(of_cases, floors().into_iter().map(|(id, spec, _, n)| (id, spec, n)).collect());
}

// The rule of §1.3, for each case: one evaluation less and the suite does not pass, however often other cases made it.
// @spec NC-GYM-CARD-PROOF-304, NC-GYM-CARD-PROOF-305, NC-GYM-CARD-PROOF-330, NC-GYM-CARD-PROOF-331
#[test]
fn an_assertion_that_a_case_skipped_once_is_named_with_the_case_and_its_two_counts() {
    assert_eq!(missing(&complete()), Vec::<String>::new());
    for (case, spec, _, floor) in floors() {
        let mut checks = complete();
        let skipped = checks.remove(checks.iter().position(|c| (c.case, c.assertion) == (case, spec)).unwrap());
        // Another case makes it instead, so the total is what it should be.
        checks.push(Check { case: "n1", ..skipped });
        let found = missing(&checks);
        let known = case == "n1";
        assert_eq!(found.len(), usize::from(!known), "{case} {spec}: {found:?}");
        assert!(known || [case, spec, &floor.to_string(), &(floor - 1).to_string()].iter().all(|w| found[0].contains(w)), "{found:?}");
    }
    assert_eq!(missing(&[]).len(), floors().len());
}

// @spec NC-GYM-CARD-PROOF-825, NC-GYM-CARD-PROOF-826
#[test]
fn every_case_and_every_entry_that_breaks_md_cites_exists_and_the_case_shows_the_entry_it_stands_in() {
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("BREAKS.md")).unwrap();
    assert_eq!(dangling(&text), Vec::<String>::new());
    let edits = [
        ("--case n1`", "--case no-such-case`", "no-such-case"),
        ("shows B-002", "shows B-777", "B-777"),
        // Both exist, and the case shows another entry.
        ("--case n10`", "--case n12`", "n12"),
        ("--case n12`", "--case n2-zero-dlq`", "n2-zero-dlq"),
        // A case that shows none.
        ("--case n4-whole`", "--case n6`", "n6"),
    ];
    for (from, to, named) in edits {
        assert_eq!(text.matches(from).count(), 1, "{from}");
        let found = dangling(&text.replace(from, to));
        assert!(found.len() == 1 && found[0].contains(named), "{to}: {found:?}");
    }
    // The line that a command prints names its own entry, on one line or wrapped.
    for shows in ["shows B-003", "shows\n  B-003"] {
        let found = dangling(&text.replace("shows B-002", shows));
        assert!(found.len() == 1 && found[0].contains("B-002") && found[0].contains("B-003"), "{found:?}");
    }
    // Another suite has cases of its own.
    assert_eq!(dangling(&text.replace("engine --case n1`", "sim --case short:1`")), Vec::<String>::new());
}

// @spec NC-GYM-CARD-PROOF-301, NC-GYM-CARD-PROOF-302, NC-GYM-CARD-PROOF-827
#[test]
fn the_halves_of_a_case_have_verdicts_of_their_own() {
    let check = |assertion, holds| Check { case: "n1", assertion, holds, detail: String::new() };
    let lines = halves(&[check("PROOF-304", true), check("PROOF-305", false), check("PROOF-497", true)]);
    assert_eq!(lines.len(), 2, "{lines:?}");
    let line = |side: &str| lines.iter().find(|l| l.contains("n1") && l.contains(side)).unwrap_or_else(|| panic!("no {side}: {lines:?}"));
    assert!(line("raw").contains("FAILED") && line("raw").contains("does not show B-002") && !line("raw").contains("shows"), "{lines:?}");
    let held = halves(&[check("PROOF-305", true), check("PROOF-497", true)]);
    assert!(held.len() == 1 && held[0].contains("ok") && held[0].contains("shows B-002"), "{held:?}");
    assert!(line("guarded").contains("ok") && !line("guarded").contains("FAILED"), "{lines:?}");
}

// @spec NC-GYM-CARD-PROOF-338, NC-GYM-CARD-PROOF-506, NC-GYM-CARD-PROOF-508
#[test]
fn the_report_fails_for_a_skipped_assertion_a_failed_check_an_error_or_rounds_that_are_missing_or_did_not_land() {
    let all = ends(&complete());
    let good = report(Scale::Fast, &all, None);
    assert!(good.passed(), "{}", good.render());
    assert_eq!((good.cases_passed, good.cases_failed), (CASES.len() as u64, 0));
    assert!(good.render().contains("not replayable"));
    let passes = |ends: &[CaseEnd]| report(Scale::Fast, ends, None).passed();
    for (case, spec, ..) in floors() {
        let mut checks = complete();
        let at = checks.iter().position(|c| (c.case, c.assertion) == (case, spec)).unwrap();
        checks[at].holds = false;
        assert!(!passes(&ends(&checks)), "{case} {spec} failed");
        checks.remove(at);
        assert!(!passes(&ends(&checks)), "{case} {spec} skipped");
    }
    for i in 0..all.len() {
        let mut without = all.clone();
        without.remove(i);
        assert!(!passes(&without), "{} never ran", all[i].case);
        let mut broken = all.clone();
        broken[i].error = Some("no space".into());
        assert!(!passes(&broken), "{} ended with an error", all[i].case);
        if let Some(rounds) = &all[i].rounds {
            for wrong in [
                None,
                Some(Rounds { started: 200, landed: 19, ..rounds.clone() }),
                Some(Rounds { broken: vec!["exits 70 and 0".into()], ..rounds.clone() }),
                Some(Rounds { planned: 0, started: 0, landed: 0, ..rounds.clone() }),
            ] {
                // The outcome of raw rounds is counted only; it is enough that they were made.
                if rounds.pairing == Pairing::Raw && wrong.as_ref().is_some_and(|w| w.started > 0) {
                    continue;
                }
                let mut changed = all.clone();
                changed[i].rounds = wrong.clone();
                assert!(!passes(&changed), "{}: {wrong:?}", all[i].case);
            }
        }
    }
    assert!(!good.single_case);
    // One case alone misses no other and has no floor, but is still held to its own assertions.
    let one = report(Scale::Fast, &all[..1], Some("n1"));
    assert!(one.single_case && one.passed(), "{}", one.render());
    assert!(one.assertions.values().all(|a| a.floor == 0), "{:?}", one.assertions);
    let mut skipped = all[0].clone();
    skipped.checks.pop();
    assert!(!report(Scale::Fast, &[skipped], Some("n1")).passed(), "the case skipped an assertion");
}

fn context(name: &str, case: Option<&str>) -> SuiteContext {
    SuiteContext { scale: Scale::Fast, binary: EXE.into(), scratch: scratch(name), case: case.map(str::to_owned) }
}

/// Whether the text has the line of the raw rounds, with the number made.
fn raw_rounds_made(text: &str) -> bool {
    text.lines().any(|l| l.contains("two raw processes") && l.contains("not replayable") && l.contains(" 20 rounds"))
}

// @spec NC-GYM-CARD-PROOF-301, NC-GYM-CARD-PROOF-302, NC-GYM-CARD-PROOF-303, NC-GYM-CARD-PROOF-330, NC-GYM-CARD-PROOF-506, NC-GYM-CARD-PROOF-507
#[test]
fn the_suite_engine_passes_with_every_case_and_every_assertion_evaluated_as_often_as_its_floor_says() {
    let report = nc_gym_card::proof::engine_attacks::engine(&context("suite", None)).unwrap();
    assert!(report.passed(), "{}", report.render());
    assert_eq!((report.cases_passed, report.cases_failed), (CASES.len() as u64, 0));
    for a in ASSERTIONS {
        let count = report.assertions.get(a.spec).unwrap_or_else(|| panic!("{} was never evaluated", a.spec));
        assert!(count.failed == 0 && count.evaluated >= a.evaluations && count.floor == a.evaluations, "{}: {count:?}", a.spec);
    }
    assert!(!report.faults.is_empty());
    assert!(report.faults.values().all(|f| f.planned > 0 && f.planned == f.landed), "{:?}", report.faults);
    assert!(raw_rounds_made(&report.render()), "{}", report.render());
}

// @spec NC-GYM-CARD-PROOF-303
#[test]
fn one_case_runs_alone_and_an_unknown_one_is_a_usage_error() {
    let report = nc_gym_card::proof::engine_attacks::engine(&context("one-case", Some("n1"))).unwrap();
    assert!(report.passed(), "{}", report.render());
    assert_eq!(report.assertions.keys().map(String::as_str).collect::<Vec<_>>(), ["PROOF-304", "PROOF-305", "PROOF-497"]);
    let e = nc_gym_card::proof::engine_attacks::engine(&context("no-case", Some("n13"))).unwrap_err();
    assert_eq!(e.exit, 64);
}

// A process that never ran is no round, whatever its exit: `false` exits 1 and leaves nothing.
// @spec NC-GYM-CARD-PROOF-752
#[test]
fn a_round_in_which_neither_process_wrote_a_life_line_is_an_error_and_not_a_count() {
    for (id, pairing) in [("n11-together-raw", Pairing::Raw), ("n11-together-lives", Pairing::Lives)] {
        let e = pair::together(id, pairing, Path::new("/bin/false"), &scratch(&format!("nobody-{id}"))).unwrap_err();
        assert!(e.message.contains("neither ran") && e.message.contains("not replayable"), "{e}");
    }
}

// A time limit that is no number is an error of every case that starts a process, and of no other.
// @spec NC-GYM-CARD-PROOF-753
#[test]
fn cases_that_end_with_an_error_are_failed_cases_the_others_still_run_and_the_command_exits_1() {
    let mut command = Command::new(EXE);
    command.args(["attack", "engine", "--scale", "fast"]).env("NC_CONFORMANCE_TIMEOUT_S", "soon");
    let o = command.current_dir(scratch("errors")).output().unwrap();
    let text = String::from_utf8_lossy(&o.stdout);
    assert_eq!(o.status.code(), Some(1), "{text}{}", String::from_utf8_lossy(&o.stderr));
    assert!(text.contains(&format!("cases: {} passed, {} failed", CASES.len() - PAIRS.len(), PAIRS.len())), "{text}");
    for (id, ..) in PAIRS {
        assert!(text.contains(&format!("{id}: ended by an error")), "{id}: {text}");
    }
}

// @spec NC-GYM-CARD-PROOF-338, NC-GYM-CARD-PROOF-506
#[test]
fn the_command_attack_engine_prints_the_raw_rounds_and_that_they_are_not_replayable() {
    let o = Command::new(EXE).args(["attack", "engine", "--scale", "fast"]).current_dir(scratch("command")).output().unwrap();
    let text = String::from_utf8_lossy(&o.stdout);
    assert_eq!(o.status.code(), Some(0), "{text}{}", String::from_utf8_lossy(&o.stderr));
    assert!(raw_rounds_made(&text), "{text}");
}
