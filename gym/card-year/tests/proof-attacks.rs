// lane: proof-attacks
//! The engine attacks N1 to N12 (`proof-design.md` §10).
//!
//! The cases run here against the real engine and the real `start`. What the lanes proof-core, proof-kill
//! and world-mutate add around them has a small stand-in, [`StandIn`]; the tests of the suite's own sides
//! wait for those lanes. The tests with [`Tampered`] show that each assertion can fail.

use nanocrick::abi::{status, NC_RECFLAG_CRC_PRESENT};
use nanocrick::savepoint::validate_bytes;
use nanocrick::{NcError, RunReport, StopReason, WireRecord};
use nc_gym_card::proof::args::WorldChoice;
use nc_gym_card::proof::compare::SinkName;
use nc_gym_card::proof::engine_attacks::cases::{self, CASES};
use nc_gym_card::proof::engine_attacks::edit::{self, Crc, Edited, Place, FORGED_EPOCH};
use nc_gym_card::proof::engine_attacks::judge::{halves, missing, report, Check, Side, ASSERTIONS};
use nc_gym_card::proof::engine_attacks::pair::{self, judge_raw, rounds, Overlap, Pairing, Round, Rounds};
use nc_gym_card::proof::engine_attacks::sides::{changed, life_args, raw_run, run_args, snapshot, CardYear, GuardedEnd, RawEnd, Sides, Snapshot};
use nc_gym_card::proof::fixtures::{fixture, Fixture};
use nc_gym_card::proof::predict::{self, PaymentModel, Prediction};
use nc_gym_card::proof::{ProofError, Scale, SuiteContext};
use nc_gym_card::run::{self, files, start, Expected, NoWrappers, Options, Verdict};
use nc_gym_card::wire::record::{checkpoint, end_of_stream, from_bytes, is_sealed, reseal, to_bytes};
use nc_gym_card::wire::RecordKind;
use nc_gym_card::world::{generate, Derivation, Manifest};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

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

// ---- What the other lanes add, in small ---------------------------------------------------------

/// The real engine and the real `start`, with stand-ins for `manifest_for_edited`, the mutated fixture, the
/// guard of `run` against lost images, its check of the barrier list, `--fresh`, the digest and `compare`.
#[derive(Default)]
struct StandIn {
    /// The fixtures asked for.
    streams: Vec<Fixture>,
    /// The labels of the altered streams described.
    labels: Vec<String>,
}

const EVIDENCE: &str = "epochs.tsv";

fn describe(base: &Manifest, dir: &Path, label: &str) -> Manifest {
    let stream = std::fs::read(dir.join(files::INGRESS)).unwrap();
    let manifest = Manifest {
        ingress_bytes: stream.len() as u64,
        ingress_sha256: Sha256::digest(&stream).into(),
        derivation: Derivation::Edited { base_ingress_sha256: base.ingress_sha256, base_kind: base.kind(), label: label.into() },
        ..base.clone()
    };
    std::fs::write(dir.join(files::MANIFEST), manifest.to_bytes()).unwrap();
    manifest
}

/// The newest valid image: epoch, ingress offset and slots.
fn newest(dir: &Path) -> Option<(u64, u64, Vec<u8>)> {
    let read = |name| {
        let file = std::fs::read(dir.join(name)).ok()?;
        let header = validate_bytes(&file).ok()?;
        let end = 4096 + header.slot_count as usize * 64;
        Some((header.epoch_id, header.ingress_record_offset, file[4096..end].to_vec()))
    };
    [files::IMAGE_A, files::IMAGE_B].into_iter().filter_map(read).max_by_key(|image| image.0)
}

fn outputs(dir: &Path) -> [u8; 32] {
    let mut hash = Sha256::new();
    for sink in [files::EGRESS, files::DLQ] {
        let sink = std::fs::read(dir.join(sink)).unwrap();
        hash.update((sink.len() as u64).to_le_bytes());
        hash.update(sink);
    }
    let (epoch, offset, slots) = newest(dir).expect("a finished run has an image");
    hash.update(epoch.to_le_bytes());
    hash.update(offset.to_le_bytes());
    hash.update(slots);
    hash.finalize().into()
}

fn printed(resumed: Option<(u64, u64)>, dir: &Path) -> String {
    let from = resumed.map_or("fresh".into(), |(epoch, record)| format!("resumed from epoch {epoch} at record {record}"));
    let digest: String = outputs(dir).iter().map(|b| format!("{b:02x}")).collect();
    format!("start      {from}\ndigest     {digest}\n")
}

/// The first dead letter that is not the record it was made from, in the bytes the host leaves alone.
fn first_bad_dead_letter(dlq: &[u8], ingress: &[u8], prediction: &Prediction) -> Option<u64> {
    let same = |(found, (position, _)): (&[u8], &(u64, _))| {
        let from = &ingress[*position as usize * 128..][..128];
        found[..45] == from[..45] && found[48..] == from[48..]
    };
    dlq.chunks_exact(128).zip(&prediction.dead_letters).position(|pair| !same(pair)).map(|i| i as u64)
}

impl Sides for StandIn {
    fn stream(&mut self, wanted: &Fixture, dir: &Path) -> Result<Manifest, ProofError> {
        self.streams.push(wanted.clone());
        let manifest = generate(&wanted.params, dir)?;
        if wanted.mutations.is_none() {
            return Ok(manifest);
        }
        // Dead letters in every interval: a poisoned copy before each TICK.
        let mut stream = Vec::new();
        for r in records(&std::fs::read(dir.join(files::INGRESS)).unwrap()) {
            if r.status_flag == status::TICK {
                let mut poisoned = r;
                poisoned.status_flag = status::POISON;
                reseal(&mut poisoned);
                stream.push(poisoned);
            }
            stream.push(r);
        }
        std::fs::write(dir.join(files::INGRESS), bytes(&stream)).unwrap();
        Ok(describe(&manifest, dir, "stand-in-for-hostile"))
    }
    fn describe(&mut self, base: &Manifest, dir: &Path, label: &str) -> Result<Manifest, ProofError> {
        self.labels.push(label.into());
        Ok(describe(base, dir, label))
    }
    fn run_to(&mut self, dir: &Path, epoch: u64) -> Result<(), ProofError> {
        let options = Options { stop_at_epoch: Some(epoch), ..Options::default() };
        let outcome = start(dir, &options, &Expected::default(), &mut NoWrappers)?;
        assert_eq!(outcome.verdict, Verdict::Pass);
        std::fs::write(dir.join(EVIDENCE), format!("format 1\nepoch {epoch}\n")).unwrap();
        Ok(())
    }
    fn raw(&mut self, dir: &Path) -> RawEnd {
        let manifest = Manifest::read(&dir.join(files::MANIFEST)).unwrap();
        raw_run(dir, &manifest, &Options::default(), &mut NoWrappers)
    }
    fn guarded(&mut self, dir: &Path, fresh: bool) -> GuardedEnd {
        let path = |name| dir.join(name);
        if fresh {
            for file in [files::IMAGE_A, files::IMAGE_B, files::EGRESS, files::DLQ, EVIDENCE] {
                let _ = std::fs::remove_file(path(file));
            }
        }
        let refused = |exit, code: &str, message: String| GuardedEnd { exit, code: Some(code.into()), message, ..GuardedEnd::default() };
        if path(EVIDENCE).exists() && !path(files::IMAGE_A).exists() && !path(files::IMAGE_B).exists() {
            return refused(65, "CARD-E-IMAGES-LOST", "put the images back, or --fresh".into());
        }
        let manifest = Manifest::read(&path(files::MANIFEST)).unwrap();
        let prediction = predict::predict(&mut predict::model(&manifest).unwrap(), &path(files::INGRESS)).unwrap();
        let expected = Expected {
            last_epoch: Some(manifest.records.checkpoint),
            egress_records: Some(prediction.egress.len() as u64),
            dead_letters: Some(prediction.dead_letters.len() as u64),
        };
        let outcome = match start(dir, &Options::default(), &expected, &mut NoWrappers) {
            Ok(outcome) => outcome,
            Err(e) => {
                let hint = if e.code == "CARD-E-IMAGE-UNTAGGED" { "; card-year run --fresh starts it over" } else { "" };
                return refused(e.exit_code, e.code, format!("{}{hint}", e.detail));
            }
        };
        let mut failed = match outcome.verdict {
            Verdict::Pass => vec![],
            Verdict::Fail(checks) => checks.iter().map(|c| format!("{:?}: required {:?}, found {:?}", c.check, c.required, c.found)).collect(),
        };
        if prediction.barriers.len() as u64 != manifest.records.checkpoint {
            failed.push(format!("barrier list: required {}, found {}", manifest.records.checkpoint, prediction.barriers.len()));
        }
        let resumed = outcome.resume.resumed.then_some((outcome.resume.epoch, outcome.resume.first_record));
        GuardedEnd { exit: i32::from(!failed.is_empty()), code: None, message: String::new(), failed, text: printed(resumed, dir) }
    }
    fn digest(&mut self, dir: &Path) -> Result<[u8; 32], ProofError> {
        Ok(outputs(dir))
    }
    fn compare(&mut self, dir: &Path) -> Result<Option<(SinkName, u64)>, ProofError> {
        let egress = records(&std::fs::read(dir.join(files::EGRESS)).unwrap());
        if let Some(i) = egress.iter().position(|r| !is_sealed(r)) {
            return Ok(Some((SinkName::Egress, i as u64)));
        }
        let manifest = Manifest::read(&dir.join(files::MANIFEST)).unwrap();
        let ingress = dir.join(files::INGRESS);
        let prediction = predict::predict(&mut predict::model(&manifest)?, &ingress)?;
        let dlq = std::fs::read(dir.join(files::DLQ)).unwrap();
        Ok(first_bad_dead_letter(&dlq, &std::fs::read(ingress).unwrap(), &prediction).map(|i| (SinkName::Dlq, i)))
    }
    /// The newest image against the oracle's slots at its barrier, and both sinks record by record; the
    /// comparison of the suite also looks at every earlier barrier.
    fn oracle(&mut self, dir: &Path, manifest: &Manifest, ingress: &[u8]) -> Result<Option<String>, ProofError> {
        let whole = dir.join("oracle-ingress.bin");
        std::fs::write(&whole, ingress).unwrap();
        let prediction = predict::predict(&mut predict::model(manifest)?, &whole)?;
        std::fs::remove_file(whole).unwrap();
        let Some((epoch, offset, slots)) = newest(dir) else { return Ok(Some("no valid image".into())) };
        let mut model = predict::model(manifest)?;
        for r in ingress.chunks_exact(128).take(offset as usize) {
            PaymentModel::push(&mut model, r.try_into().unwrap());
        }
        let last = prediction.barriers.last().map(|b| (b.epoch_id, b.position + 1));
        if last != Some((epoch, offset)) {
            return Ok(Some(format!("last commit {epoch} at {offset}, oracle {last:?}")));
        }
        if PaymentModel::slots(&model) != slots {
            return Ok(Some(format!("slots differ at epoch {epoch}")));
        }
        let egress = records(&std::fs::read(dir.join(files::EGRESS)).unwrap());
        let source = records(ingress);
        let wanted = prediction.egress.iter().map(|&p| source[p as usize]);
        if egress.len() != prediction.egress.len() || !egress.iter().zip(wanted).all(|(e, w)| (e.sequence_id, e.domain_id, e.primary_value) == (w.sequence_id, w.domain_id, w.primary_value)) {
            return Ok(Some("egress differs".into()));
        }
        let dlq = std::fs::read(dir.join(files::DLQ)).unwrap();
        if dlq.len() != prediction.dead_letters.len() * 128 || first_bad_dead_letter(&dlq, ingress, &prediction).is_some() {
            return Ok(Some("dead letters differ".into()));
        }
        Ok(None)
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
    compare: Option<Option<(SinkName, u64)>>,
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
        self.compare.map_or_else(|| self.inner.compare(dir), Ok)
    }
    fn oracle(&mut self, dir: &Path, manifest: &Manifest, ingress: &[u8]) -> Result<Option<String>, ProofError> {
        self.oracle.map_or_else(|| self.inner.oracle(dir, manifest, ingress), |why| Ok(Some(why.into())))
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

// ---- Each assertion can fail --------------------------------------------------------------------

/// Every case in one process with its raw and its guarded assertions.
const HALVES: [(&str, &[&str], &[&str]); 23] = [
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
];

/// The cases that reproduce an entry of `BREAKS.md`, the N11 ones aside.
fn entry(id: &str) -> Option<&'static str> {
    match id {
        "n1" => Some("B-002"),
        "n2-flip-egress" | "n2-flip-dlq" | "n2-zero-egress" | "n2-zero-dlq" => Some("B-003"),
        "n3-middle-resealed" | "n3-middle-cleared" => Some("B-004"),
        _ => None,
    }
}

fn refuses(_: &Path) -> RawEnd {
    RawEnd { result: Err(NcError::new("NC-E-INVARIANT", "an engine that refuses")), first_record: None }
}

// An engine that was fixed turns the raw half red and names the entry that is stale.
// @spec NC-GYM-CARD-PROOF-305, NC-GYM-CARD-PROOF-309, NC-GYM-CARD-PROOF-310, NC-GYM-CARD-PROOF-311, NC-GYM-CARD-PROOF-315, NC-GYM-CARD-PROOF-317, NC-GYM-CARD-PROOF-320, NC-GYM-CARD-PROOF-323, NC-GYM-CARD-PROOF-325, NC-GYM-CARD-PROOF-326, NC-GYM-CARD-PROOF-327, NC-GYM-CARD-PROOF-328, NC-GYM-CARD-PROOF-330, NC-GYM-CARD-PROOF-339, NC-GYM-CARD-PROOF-497, NC-GYM-CARD-PROOF-498, NC-GYM-CARD-PROOF-499, NC-GYM-CARD-PROOF-500, NC-GYM-CARD-PROOF-501, NC-GYM-CARD-PROOF-502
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
        Ok(_) => GuardedEnd { text: printed(None, dir), ..GuardedEnd::default() },
        Err(e) => GuardedEnd { exit: e.exit_code, code: Some(e.code.into()), message: e.detail, ..GuardedEnd::default() },
    }
}

// @spec NC-GYM-CARD-PROOF-304, NC-GYM-CARD-PROOF-312, NC-GYM-CARD-PROOF-313, NC-GYM-CARD-PROOF-314, NC-GYM-CARD-PROOF-316, NC-GYM-CARD-PROOF-319, NC-GYM-CARD-PROOF-322, NC-GYM-CARD-PROOF-324, NC-GYM-CARD-PROOF-329, NC-GYM-CARD-PROOF-340
#[test]
fn when_nothing_guards_the_run_every_assertion_that_requires_a_refusal_or_a_failed_check_fails() {
    // N7 is the engine's own refusal; N2, N5 and N9 require exit 0.
    let guarded = HALVES.into_iter().filter(|(id, ..)| !["n2", "n5", "n7", "n9"].iter().any(|n| id.starts_with(n)));
    for (id, _, specs) in guarded.chain([("n12", &[][..], &["PROOF-340"][..])]) {
        fails("no-guard", id, specs, &mut Tampered { guarded: Some(no_guard), ..Tampered::default() });
    }
}

/// Every assertion that requires a refusal, and whether it requires unchanged files or sinks.
const REFUSALS: [(&str, &str, bool); 9] = [
    ("n1", "PROOF-304", true),
    ("n4-whole", "PROOF-314", true),
    ("n4-trimmed", "PROOF-316", true),
    ("n6", "PROOF-319", true),
    ("n7-egress", "PROOF-321", true),
    ("n7-dlq", "PROOF-321", true),
    ("n8-no-final-checkpoint", "PROOF-322", false),
    ("n8-cut", "PROOF-324", false),
    ("n12", "PROOF-340", true),
];

// @spec NC-GYM-CARD-PROOF-496
#[test]
fn a_refusal_with_exit_65_and_another_code_name_fails_the_guarded_half() {
    for (id, spec, _) in REFUSALS {
        for code in [Some("CARD-E-MANIFEST".to_string()), None] {
            let after = move |_: &Path, end: GuardedEnd| GuardedEnd { exit: 65, code: code.clone(), ..end };
            fails("wrong-code", id, &[spec], &mut Tampered { after_guarded: Some(Box::new(after)), ..Tampered::default() });
        }
    }
}

// @spec NC-GYM-CARD-PROOF-304, NC-GYM-CARD-PROOF-314, NC-GYM-CARD-PROOF-316, NC-GYM-CARD-PROOF-319, NC-GYM-CARD-PROOF-321, NC-GYM-CARD-PROOF-340
#[test]
fn a_refusal_with_the_right_code_that_touched_a_sink_fails_the_guarded_half() {
    for (id, spec, unchanged) in REFUSALS {
        if unchanged {
            let after = |dir: &Path, end| {
                std::fs::write(dir.join(files::DLQ), [0; 128 * 3 + 1]).unwrap();
                end
            };
            fails("touched", id, &[spec], &mut Tampered { after_guarded: Some(Box::new(after)), ..Tampered::default() });
        }
    }
}

// The one line that asks for unchanged files where the design's reader may expect only the sinks.
// @spec NC-GYM-CARD-PROOF-304, NC-GYM-CARD-PROOF-319, NC-GYM-CARD-PROOF-340
#[test]
fn a_refusal_that_removed_a_savepoint_image_fails_where_every_file_must_be_unchanged() {
    for (id, spec) in [("n1", "PROOF-304"), ("n6", "PROOF-319"), ("n12", "PROOF-340")] {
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
    for (id, spec) in of_330.chain([("n1", "PROOF-305"), ("n12", "PROOF-341")]) {
        let checks = fails("oracle", id, &[spec], &mut Tampered { oracle: Some("egress record 3 differs"), ..Tampered::default() });
        assert!(checks.iter().any(|c| c.assertion == spec && c.detail.contains("egress record 3 differs")), "{checks:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-306, NC-GYM-CARD-PROOF-307
#[test]
fn a_digest_that_does_not_show_the_damage_fails_the_guarded_half_of_n2() {
    for (id, spec) in [("n2-flip-egress", "PROOF-306"), ("n2-flip-dlq", "PROOF-306"), ("n2-zero-egress", "PROOF-307"), ("n2-zero-dlq", "PROOF-307")] {
        let mut sides = Tampered { digest: Some(Box::new(|_, _| [7; 32])), ..Tampered::default() };
        // The text of the run carries the digest too.
        sides.after_guarded = Some(Box::new(|_, end| GuardedEnd { text: format!("start      fresh\ndigest     {}\n", "07".repeat(32)), ..end }));
        fails("same-digest", id, &[spec], &mut sides);
    }
}

// @spec NC-GYM-CARD-PROOF-315, NC-GYM-CARD-PROOF-318, NC-GYM-CARD-PROOF-501, NC-GYM-CARD-PROOF-503, NC-GYM-CARD-PROOF-504
#[test]
fn outputs_that_are_not_those_of_the_undisturbed_run_fail_the_assertions_that_require_them() {
    for (id, specs) in [
        ("n4-whole", &["PROOF-315"][..]),
        ("n5-older", &["PROOF-318", "PROOF-501"]),
        ("n5-newer", &["PROOF-318", "PROOF-501"]),
        ("n9-amount", &["PROOF-503"]),
        ("n9-tick", &["PROOF-504"]),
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
fn compare_that_names_nothing_or_another_record_or_the_other_sink_fails_n2() {
    let far = 1 << 40;
    for (id, answers) in [
        ("n2-flip-egress", [None, Some((SinkName::Egress, far)), Some((SinkName::Dlq, 0))]),
        ("n2-zero-dlq", [None, Some((SinkName::Dlq, far)), Some((SinkName::Egress, 0))]),
    ] {
        for answer in answers {
            fails("compare", id, &["PROOF-308"], &mut Tampered { compare: Some(answer), ..Tampered::default() });
        }
    }
}

// The run tag alone makes the state differ from the first stream's, so the sinks have to be looked at.
// @spec NC-GYM-CARD-PROOF-497
#[test]
fn n1_fails_when_the_mixed_run_left_the_egress_of_the_first_stream() {
    let dir = scratch("first-stream-alone");
    generate(&fixture("short").unwrap().params, &dir).unwrap();
    assert!(StandIn::default().raw(&dir).result.is_ok());
    let egress = std::fs::read(dir.join(files::EGRESS)).unwrap();
    let after = move |dir: &Path, end| {
        std::fs::write(dir.join(files::EGRESS), &egress).unwrap();
        end
    };
    fails("first-egress", "n1", &["PROOF-497"], &mut Tampered { after_raw: Some(Box::new(after)), ..Tampered::default() });
}

// @spec NC-GYM-CARD-PROOF-498
#[test]
fn n2_fails_when_the_raw_run_repaired_the_sink() {
    let heal = |dir: &Path, end| {
        let path = dir.join(files::EGRESS);
        let mut healed = std::fs::read(&path).unwrap();
        for record in healed.chunks_exact_mut(128) {
            if !is_sealed(&from_bytes((&*record).try_into().unwrap())) {
                record.fill(0xEE);
            }
        }
        std::fs::write(path, healed).unwrap();
        end
    };
    for id in ["n2-flip-egress", "n2-zero-egress"] {
        fails("healed", id, &["PROOF-498"], &mut Tampered { after_raw: Some(Box::new(heal)), ..Tampered::default() });
    }
}

fn with_report(end: RawEnd, change: fn(&mut RunReport)) -> RawEnd {
    let mut end = end;
    if let Ok(report) = &mut end.result {
        change(report);
    }
    end
}

// A raw run that succeeds or fails as required and is wrong in the one fact the line names.
// @spec NC-GYM-CARD-PROOF-309, NC-GYM-CARD-PROOF-310, NC-GYM-CARD-PROOF-311, NC-GYM-CARD-PROOF-315, NC-GYM-CARD-PROOF-317, NC-GYM-CARD-PROOF-320, NC-GYM-CARD-PROOF-323, NC-GYM-CARD-PROOF-325, NC-GYM-CARD-PROOF-326, NC-GYM-CARD-PROOF-328, NC-GYM-CARD-PROOF-339, NC-GYM-CARD-PROOF-499, NC-GYM-CARD-PROOF-500, NC-GYM-CARD-PROOF-501, NC-GYM-CARD-PROOF-502
#[test]
fn a_raw_run_that_is_wrong_in_the_one_fact_a_line_names_fails_that_line() {
    type Change = fn(&Path, RawEnd) -> RawEnd;
    let resumed_elsewhere: Change = |_, end| RawEnd { first_record: Some(1), ..end };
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
        let (stream, _, prediction) = short();
        let egress: Vec<u8> = prediction.egress.iter().flat_map(|&p| stream[p as usize * 128..][..128].to_vec()).collect();
        std::fs::write(dir.join(files::EGRESS), egress).unwrap();
        end
    };
    let sinks_cut: Change = |dir, end| {
        std::fs::write(dir.join(files::EGRESS), []).unwrap();
        end
    };
    let changes: [(&str, &str, Change); 18] = [
        ("n3-middle-stale", "PROOF-309", no_dead_letters),
        ("n3-middle-resealed", "PROOF-310", no_dead_letters),
        ("n3-middle-resealed", "PROOF-311", one_commit_more),
        ("n3-last-cleared", "PROOF-311", one_commit_more),
        ("n3-last-stale", "PROOF-499", other_epoch),
        ("n3-last-resealed", "PROOF-500", other_epoch),
        ("n4-whole", "PROOF-315", resumed_elsewhere),
        ("n4-trimmed", "PROOF-317", whole_egress),
        ("n5-older", "PROOF-501", resumed_elsewhere),
        ("n5-newer", "PROOF-501", resumed_elsewhere),
        ("n6", "PROOF-320", other_error),
        ("n7-egress", "PROOF-502", other_error),
        ("n7-dlq", "PROOF-502", sinks_cut),
        ("n8-no-final-checkpoint", "PROOF-323", egress_as_exported),
        ("n8-cut", "PROOF-325", other_error),
        ("n9-amount", "PROOF-326", no_dead_letters),
        ("n10", "PROOF-328", one_record_more),
        ("n12", "PROOF-339", resumed_elsewhere),
    ];
    for (id, spec, change) in changes {
        fails("one-fact", id, &[spec], &mut Tampered { after_raw: Some(Box::new(change)), ..Tampered::default() });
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
    assert!([Some(RecordKind::AuthDecide), Some(RecordKind::AuthRecord)].contains(&RecordKind::from_code(a.category_code)));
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
    for (id, ..) in HALVES.into_iter().chain([("n12", &[][..], &[][..])]) {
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
    let altered = ["n1", "n3-middle-stale", "n3-last-cleared", "n4-trimmed", "n8-no-final-checkpoint", "n8-cut", "n9-amount", "n9-tick", "n10", "n12"];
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
#[ignore = "needs lane world-mutate"]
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
    for other in [Some(74), Some(75), Some(1), None] {
        let r = rounds("n11-together-runs", Pairing::Runs, 1, &mut |_| Ok(Round { exits: [other, Some(75)], right: true })).unwrap();
        let of_335: Vec<bool> = r.checks.iter().filter(|c| c.assertion == "PROOF-335").map(|c| c.holds).collect();
        assert_eq!(of_335, [false], "{other:?}");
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

// @spec NC-GYM-CARD-PROOF-338, NC-GYM-CARD-PROOF-506
#[test]
fn raw_rounds_are_counted_not_judged_and_every_line_says_not_replayable() {
    let raw = rounds("n11-together-raw", Pairing::Raw, 23, &mut |n| Ok(Round { exits: [Some(0), Some(74)], right: n >= 17 })).unwrap();
    assert_eq!((raw.started, raw.wrong, raw.checks.len(), raw.complete()), (23, 17, 0, true));
    let line = raw.line();
    assert!(line.contains("23") && line.contains("17") && line.contains("not replayable"), "{line}");
    let runs = rounds("n11-together-runs", Pairing::Runs, 2, &mut |_| Ok(REFUSED)).unwrap();
    assert!(runs.line().contains("not replayable"));
}

fn overlapped() -> Overlap {
    let record = |n: u8| [n; 128];
    let file = |ns: &[u8]| ns.iter().flat_map(|&n| record(n)).collect::<Vec<u8>>();
    Overlap { ended: [Some(0), Some(0)], landed: true, egress: file(&[1, 2, 3, 3]), reference: file(&[1, 2, 3, 4]) }
}

// @spec NC-GYM-CARD-PROOF-331, NC-GYM-CARD-PROOF-505
#[test]
fn the_raw_overlap_requires_egress_of_the_right_length_with_other_records_and_two_exits_of_0() {
    let verdict = |o: &Overlap| judge_raw("n11-overlap-raw", o).iter().map(|c| (c.assertion, c.holds)).collect::<Vec<_>>();
    assert_eq!(verdict(&overlapped()), [("PROOF-331", true), ("PROOF-505", true), ("PROOF-505", true)]);
    let mut healed = overlapped();
    healed.egress = healed.reference.clone();
    let checks = judge_raw("n11-overlap-raw", &healed);
    assert!(!checks[0].holds && checks[0].detail.contains("stale") && checks[0].detail.contains("B-001"), "{checks:?}");
    let mut longer = overlapped();
    longer.egress.extend([5; 128]);
    assert!(!verdict(&longer)[0].1);
    assert_eq!(verdict(&Overlap { ended: [Some(0), Some(74)], ..overlapped() }).iter().filter(|(_, holds)| !holds).count(), 1);
}

// Without the check the assertion stays below its floor and the suite fails.
// @spec NC-GYM-CARD-PROOF-331
#[test]
fn an_overlap_whose_second_process_did_not_die_after_a_later_commit_is_no_evaluation() {
    let checks = judge_raw("n11-overlap-raw", &Overlap { landed: false, ..overlapped() });
    assert!(checks.iter().all(|c| c.assertion != "PROOF-331"), "{checks:?}");
}

// @spec NC-GYM-CARD-PROOF-331, NC-GYM-CARD-PROOF-505
#[test]
#[ignore = "needs lanes proof-core, proof-kill"]
fn n11_two_raw_lives_leave_egress_with_records_twice_and_others_missing() {
    let checks = pair::overlap("n11-overlap-raw", Pairing::Raw, Path::new(EXE), &scratch("overlap-raw")).unwrap();
    assert_eq!(count(&checks), BTreeMap::from([("PROOF-331", 1), ("PROOF-505", 2)]));
    assert!(checks.iter().all(|c| c.holds), "{checks:?}");
}

// @spec NC-GYM-CARD-PROOF-332, NC-GYM-CARD-PROOF-333
#[test]
#[ignore = "needs lanes proof-core, proof-kill"]
fn n11_a_second_run_beside_a_paused_one_exits_75_changes_nothing_and_the_first_finishes_right() {
    let checks = pair::overlap("n11-overlap-runs", Pairing::Runs, Path::new(EXE), &scratch("overlap-runs")).unwrap();
    assert_eq!(count(&checks), BTreeMap::from([("PROOF-332", 1), ("PROOF-333", 1)]));
    assert!(checks.iter().all(|c| c.holds), "{checks:?}");
}

// @spec NC-GYM-CARD-PROOF-334
#[test]
#[ignore = "needs lanes proof-core, proof-kill"]
fn n11_a_second_life_beside_a_paused_one_is_refused_by_the_lock_of_start() {
    let checks = pair::overlap("n11-overlap-lives", Pairing::Lives, Path::new(EXE), &scratch("overlap-lives")).unwrap();
    assert_eq!(count(&checks), BTreeMap::from([("PROOF-334", 1)]));
    assert!(checks.iter().all(|c| c.holds), "{checks:?}");
}

// @spec NC-GYM-CARD-PROOF-335, NC-GYM-CARD-PROOF-336, NC-GYM-CARD-PROOF-507
#[test]
#[ignore = "needs lanes proof-core, proof-kill"]
fn n11_twenty_rounds_of_each_guarded_pairing_land_and_none_leaves_wrong_outputs() {
    for (id, pairing) in [("n11-together-runs", Pairing::Runs), ("n11-together-lives", Pairing::Lives)] {
        let r = pair::together(id, pairing, Path::new(EXE), &scratch(id)).unwrap();
        assert_eq!((r.planned, r.landed, r.wrong), (20, 20, 0), "{}", r.line());
        assert!(r.checks.iter().all(|c| c.holds), "{:?}", r.checks);
    }
}

// ---- The suite ----------------------------------------------------------------------------------

/// Requirement line, half and least number of evaluations of every assertion of the suite.
const FLOORS: [(&str, Side, u64); 43] = [
    ("PROOF-304", Side::Guarded, 1),
    ("PROOF-305", Side::Raw, 1),
    ("PROOF-306", Side::Guarded, 2),
    ("PROOF-307", Side::Guarded, 2),
    ("PROOF-308", Side::Guarded, 4),
    ("PROOF-309", Side::Raw, 1),
    ("PROOF-310", Side::Raw, 2),
    ("PROOF-311", Side::Raw, 4),
    ("PROOF-312", Side::Guarded, 3),
    ("PROOF-313", Side::Guarded, 3),
    ("PROOF-314", Side::Guarded, 1),
    ("PROOF-315", Side::Raw, 1),
    ("PROOF-316", Side::Guarded, 1),
    ("PROOF-317", Side::Raw, 1),
    ("PROOF-318", Side::Guarded, 2),
    ("PROOF-319", Side::Guarded, 1),
    ("PROOF-320", Side::Raw, 1),
    ("PROOF-321", Side::Guarded, 2),
    ("PROOF-322", Side::Guarded, 1),
    ("PROOF-323", Side::Raw, 1),
    ("PROOF-324", Side::Guarded, 1),
    ("PROOF-325", Side::Raw, 1),
    ("PROOF-326", Side::Raw, 1),
    ("PROOF-327", Side::Raw, 1),
    ("PROOF-328", Side::Raw, 1),
    ("PROOF-329", Side::Guarded, 1),
    ("PROOF-330", Side::Raw, 11),
    ("PROOF-331", Side::Raw, 1),
    ("PROOF-332", Side::Guarded, 1),
    ("PROOF-333", Side::Guarded, 1),
    ("PROOF-334", Side::Guarded, 1),
    ("PROOF-335", Side::Guarded, 40),
    ("PROOF-336", Side::Guarded, 40),
    ("PROOF-339", Side::Raw, 1),
    ("PROOF-340", Side::Guarded, 1),
    ("PROOF-341", Side::Guarded, 1),
    ("PROOF-497", Side::Raw, 1),
    ("PROOF-498", Side::Raw, 4),
    ("PROOF-499", Side::Raw, 1),
    ("PROOF-500", Side::Raw, 2),
    ("PROOF-501", Side::Raw, 2),
    ("PROOF-502", Side::Raw, 2),
    ("PROOF-503", Side::Guarded, 1),
];
/// The same for the last two.
const MORE_FLOORS: [(&str, Side, u64); 2] = [("PROOF-504", Side::Guarded, 1), ("PROOF-505", Side::Raw, 2)];

fn floors() -> impl Iterator<Item = (&'static str, Side, u64)> {
    FLOORS.into_iter().chain(MORE_FLOORS)
}

/// As many passing checks as the suite makes at the least.
fn complete() -> Vec<Check> {
    floors().flat_map(|(assertion, _, n)| (0..n).map(move |_| Check { case: "n1", assertion, holds: true, detail: String::new() })).collect()
}

// @spec NC-GYM-CARD-PROOF-301, NC-GYM-CARD-PROOF-302
#[test]
fn the_table_names_every_assertion_of_both_halves_with_its_floor_and_the_break_it_reproduces() {
    let table: BTreeSet<_> = ASSERTIONS.iter().map(|a| (a.spec, a.side, a.evaluations)).collect();
    assert_eq!((table.len(), ASSERTIONS.len()), (45, 45));
    assert_eq!(table, floors().collect());
    let breaks: BTreeSet<_> = ASSERTIONS.iter().filter_map(|a| Some((a.reproduces?, a.spec))).collect();
    assert!(breaks.is_superset(&BTreeSet::from([("B-001", "PROOF-331"), ("B-002", "PROOF-305"), ("B-003", "PROOF-498"), ("B-004", "PROOF-310")])));
    assert!(ASSERTIONS.iter().all(|a| a.reproduces.is_none() || a.side == Side::Raw), "a break is shown by the bare engine");
}

// @spec NC-GYM-CARD-PROOF-303
#[test]
fn the_cases_are_those_of_the_table_of_the_design_each_once() {
    let ids: Vec<&str> = CASES.iter().map(|c| c.id).collect();
    assert_eq!(ids.iter().collect::<BTreeSet<_>>().len(), ids.len());
    let in_process: BTreeSet<&str> = CASES.iter().filter(|c| !c.processes).map(|c| c.id).collect();
    assert_eq!(in_process, HALVES.iter().map(|h| h.0).chain(["n12"]).collect());
    let processes: BTreeSet<&str> = CASES.iter().filter(|c| c.processes).map(|c| c.id).collect();
    let pairs = ["n11-overlap-raw", "n11-overlap-runs", "n11-overlap-lives", "n11-together-raw", "n11-together-runs", "n11-together-lives"];
    assert_eq!(processes, pairs.into());
    let attacks: BTreeSet<String> = CASES.iter().map(|c| c.attack.to_string()).collect();
    assert_eq!(attacks, (1..=12).map(|n| format!("N{n}")).collect());
}

// The rule of §1.3, for each assertion: one evaluation less and the suite does not pass.
// @spec NC-GYM-CARD-PROOF-304, NC-GYM-CARD-PROOF-305, NC-GYM-CARD-PROOF-330, NC-GYM-CARD-PROOF-331
#[test]
fn an_assertion_that_was_skipped_once_is_named_with_its_two_counts() {
    assert_eq!(missing(&complete()), Vec::<String>::new());
    for (spec, _, floor) in floors() {
        let mut checks = complete();
        checks.remove(checks.iter().position(|c| c.assertion == spec).unwrap());
        let found = missing(&checks);
        assert_eq!(found.len(), 1, "{spec}: {found:?}");
        assert!(found[0].contains(spec) && found[0].contains(&floor.to_string()) && found[0].contains(&(floor - 1).to_string()), "{found:?}");
    }
    assert_eq!(missing(&[]).len(), 45);
}

// @spec NC-GYM-CARD-PROOF-301, NC-GYM-CARD-PROOF-302
#[test]
fn the_halves_of_a_case_have_verdicts_of_their_own() {
    let check = |assertion, holds| Check { case: "n1", assertion, holds, detail: String::new() };
    let lines = halves(&[check("PROOF-304", true), check("PROOF-305", false), check("PROOF-497", true)]);
    assert_eq!(lines.len(), 2, "{lines:?}");
    let line = |side: &str| lines.iter().find(|l| l.contains("n1") && l.contains(side)).unwrap_or_else(|| panic!("no {side}: {lines:?}"));
    assert!(line("raw").contains("FAILED") && line("raw").contains("B-002"), "{lines:?}");
    assert!(line("guarded").contains("ok") && !line("guarded").contains("FAILED"), "{lines:?}");
}

fn landed(pairing: Pairing) -> Rounds {
    Rounds { pairing, planned: 20, started: 20, landed: if pairing == Pairing::Raw { 0 } else { 20 }, wrong: 0, checks: vec![] }
}

// @spec NC-GYM-CARD-PROOF-338, NC-GYM-CARD-PROOF-506, NC-GYM-CARD-PROOF-508
#[test]
#[ignore = "needs lane proof-kill"]
fn the_report_fails_for_a_skipped_assertion_a_failed_check_or_rounds_that_did_not_land() {
    let all = [Pairing::Raw, Pairing::Runs, Pairing::Lives].map(landed);
    let good = report(Scale::Fast, &complete(), &all, None);
    assert!(good.passed(), "{}", good.render());
    assert!(good.render().contains("not replayable"));
    for (spec, ..) in floors() {
        let mut checks = complete();
        let at = checks.iter().position(|c| c.assertion == spec).unwrap();
        checks[at].holds = false;
        assert!(!report(Scale::Fast, &checks, &all, None).passed(), "{spec} failed");
        checks.remove(at);
        assert!(!report(Scale::Fast, &checks, &all, None).passed(), "{spec} skipped");
    }
    let mut short_of_one = all.clone();
    short_of_one[2] = Rounds { started: 200, landed: 19, ..landed(Pairing::Lives) };
    assert!(!report(Scale::Fast, &complete(), &short_of_one, None).passed());
    // One case alone has no floors.
    assert!(report(Scale::Fast, &complete()[..1], &[], Some("n1")).passed());
}

fn context(name: &str, case: Option<&str>) -> SuiteContext {
    SuiteContext { scale: Scale::Fast, binary: EXE.into(), scratch: scratch(name), case: case.map(str::to_owned) }
}

// @spec NC-GYM-CARD-PROOF-301, NC-GYM-CARD-PROOF-302, NC-GYM-CARD-PROOF-303, NC-GYM-CARD-PROOF-330, NC-GYM-CARD-PROOF-506, NC-GYM-CARD-PROOF-507
#[test]
#[ignore = "needs lanes proof-core, proof-kill, world-mutate"]
fn the_suite_engine_passes_with_every_assertion_evaluated_as_often_as_its_floor_says() {
    let report = nc_gym_card::proof::engine_attacks::engine(&context("suite", None)).unwrap();
    assert!(report.passed(), "{}", report.render());
    for (spec, _, floor) in floors() {
        let count = report.assertions.get(spec).unwrap_or_else(|| panic!("{spec} was never evaluated"));
        assert!(count.failed == 0 && count.evaluated >= floor && count.floor == floor, "{spec}: {count:?}");
    }
    assert!(report.faults.values().all(|f| f.planned > 0 && f.planned == f.landed), "{:?}", report.faults);
}

// @spec NC-GYM-CARD-PROOF-303
#[test]
#[ignore = "needs lanes proof-core, proof-kill, world-mutate"]
fn one_case_runs_alone_and_an_unknown_one_is_a_usage_error() {
    let report = nc_gym_card::proof::engine_attacks::engine(&context("one-case", Some("n1"))).unwrap();
    assert!(report.passed(), "{}", report.render());
    assert_eq!(report.assertions.keys().map(String::as_str).collect::<Vec<_>>(), ["PROOF-304", "PROOF-305", "PROOF-497"]);
    let e = nc_gym_card::proof::engine_attacks::engine(&context("no-case", Some("n13"))).unwrap_err();
    assert_eq!(e.exit, 64);
}

// @spec NC-GYM-CARD-PROOF-338, NC-GYM-CARD-PROOF-506
#[test]
#[ignore = "needs lanes proof-core, proof-kill, world-mutate"]
fn the_command_attack_engine_prints_the_raw_rounds_and_that_they_are_not_replayable() {
    let o = Command::new(EXE).args(["attack", "engine", "--scale", "fast"]).current_dir(scratch("command")).output().unwrap();
    let text = String::from_utf8_lossy(&o.stdout);
    assert_eq!(o.status.code(), Some(0), "{text}{}", String::from_utf8_lossy(&o.stderr));
    assert!(text.contains("not replayable"), "{text}");
}
