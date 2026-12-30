// lane: proof-core
//! What `run` refuses, expects and checks, and how a command ends, as functions of values made by hand.
use crate::support::*;
use nanocrick::{NcError, RunReport, StopReason};
use nc_gym_card::proof::args::{AttackArgs, EpochSelection, WorldChoice};
use nc_gym_card::proof::attack_cmd::{attack_with, SuiteEnd};
use nc_gym_card::proof::common::code;
use nc_gym_card::proof::epochs::{EpochLine, Epochs, Mark};
use nc_gym_card::proof::predict::{Barrier, Prediction};
use nc_gym_card::proof::run_cmd::{self, Findings};
use nc_gym_card::proof::{cli, rundir, CommandEnd, ProofError, Scale, Suite};
use nc_gym_card::run::{error, EndCheck, EndValue, Expected, FailedCheck, ResumePoint, Verdict};
use nc_gym_card::world::{Derivation, Kind, Manifest, MutationRequest, WorldError};
use nc_gym_card_oracle::DeadLetter;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

// ---- how a command ends ----

// @spec NC-GYM-CARD-PROOF-014, NC-GYM-CARD-PROOF-015
#[test]
fn a_failed_check_exits_1_before_an_unavailable_part_exits_2() {
    let end = |failed: &[&str], unavailable: &[&str]| CommandEnd {
        failed: failed.iter().map(|s| s.to_string()).collect(),
        unavailable: unavailable.iter().map(|s| s.to_string()).collect(),
    };
    assert_eq!(end(&[], &[]).exit_code(), 0);
    assert_eq!(end(&["a check"], &[]).exit_code(), 1);
    assert_eq!(end(&[], &["an epoch"]).exit_code(), 2);
    assert_eq!(end(&["a check"], &["an epoch"]).exit_code(), 1);
}

// @spec NC-GYM-CARD-PROOF-016, NC-GYM-CARD-PROOF-419, NC-GYM-CARD-PROOF-485
#[test]
fn an_error_keeps_its_exit_code_and_ends_stderr_with_one_line_of_code_name_and_message() {
    for (name, exit) in [
        ("NC-E-USAGE", 64),
        ("NC-E-SAVEPOINT-INVALID", 65),
        ("NC-E-INPUT-MISSING", 66),
        ("NC-E-INVARIANT", 70),
        ("NC-E-IO", 74),
        ("NC-E-PARTITION", 78),
    ] {
        let e = ProofError::from(NcError::new(name, "what went\nwrong"));
        assert_eq!((e.exit, e.code), (exit, Some(name)));
        let line = cli::error_line(&e);
        assert!(line.contains(name) && line.contains("what went") && line.contains("wrong"), "{line}");
        assert_eq!(line.trim_end().lines().count(), 1, "{line:?}");
    }
    for exit in [64, 65, 66, 70, 74] {
        let e = ProofError::from(WorldError::new(exit, "accounts is 0"));
        assert_eq!(e.exit, exit);
        assert!(cli::error_line(&e).contains("accounts is 0"));
    }
    // The refusals of `run` itself, by the second table of §2.
    for (name, text, exit) in [
        (code::LOCKED, "CARD-E-LOCKED", 75),
        (code::STREAM_DIFFERS, "CARD-E-STREAM-DIFFERS", 65),
        (code::STREAM_LOST, "CARD-E-STREAM-LOST", 65),
        (code::EVIDENCE, "CARD-E-EVIDENCE", 65),
        (code::IMAGES_LOST, "CARD-E-IMAGES-LOST", 65),
    ] {
        let e = ProofError::refusal(name, "why");
        assert_eq!((e.exit, e.code, &*e.message), (exit, Some(text), "why"));
        assert!(cli::error_line(&e).contains(text));
    }
}

// @spec NC-GYM-CARD-PROOF-054, NC-GYM-CARD-PROOF-421
#[test]
fn every_failed_end_check_becomes_a_failed_check_with_the_value_required_and_found() {
    assert!(run_cmd::verdict_failures(&Verdict::Pass).is_empty());
    let failed = |check, required, found| FailedCheck { check, required, found };
    let verdict = Verdict::Fail(vec![
        failed(EndCheck::Stop, EndValue::Stop(StopReason::EndOfStream), EndValue::Stop(StopReason::EndOfInput)),
        failed(EndCheck::RecordsRead, EndValue::Number(1_403), EndValue::Number(1_402)),
        failed(EndCheck::LastCommit, EndValue::Number(1_401), EndValue::NoImage),
        failed(EndCheck::LastEpoch, EndValue::Number(90), EndValue::Number(80)),
        failed(EndCheck::EgressRecords, EndValue::Number(701), EndValue::Number(702)),
        failed(EndCheck::DeadLetters, EndValue::Number(0), EndValue::Number(33)),
    ]);
    let texts = run_cmd::verdict_failures(&verdict);
    assert_eq!(texts.len(), 6);
    for (i, parts) in [
        &["Stop", "EndOfStream", "EndOfInput"][..],
        &["RecordsRead", "1403", "1402"],
        &["LastCommit", "1401", "no image"],
        &["LastEpoch", "90", "80"],
        &["EgressRecords", "701", "702"],
        &["DeadLetters", "0", "33"],
    ]
    .iter()
    .enumerate()
    {
        for part in *parts {
            assert!(texts[i].contains(part), "{part} is missing from: {}", texts[i]);
        }
    }
    assert_eq!(CommandEnd { failed: texts, unavailable: vec![] }.exit_code(), 1);
}

// @spec NC-GYM-CARD-PROOF-057
#[test]
fn only_the_error_of_an_untagged_image_gains_the_way_to_start_over() {
    let mut untagged = NcError::new("NC-E-IO", "sp.a carries no run tag");
    (untagged.code, untagged.exit_code) = (error::IMAGE_UNTAGGED, 65);
    let e = run_cmd::explain(untagged);
    assert_eq!((e.exit, e.code), (65, Some("CARD-E-IMAGE-UNTAGGED")));
    assert!(e.message.contains("sp.a carries no run tag") && e.message.contains("card-year run --fresh"), "{}", e.message);
    let other = run_cmd::explain(NcError::new("NC-E-SINK-SHORT", "egress.bin is short"));
    assert_eq!(other, ProofError { exit: 65, code: Some("NC-E-SINK-SHORT"), message: "egress.bin is short".into() });
}

// ---- guards ----

// @spec NC-GYM-CARD-PROOF-484, NC-GYM-CARD-PROOF-485
#[test]
fn a_directory_that_lost_its_stream_is_told_from_one_that_never_had_one() {
    let (life, epoch) = ("format 1\nlife\t0\t0\t0\n".to_owned(), epoch_text("closed", 0, 1));
    let with_epoch = format!("{life}{epoch}");
    let partial = format!("{life}{}", epoch.trim_end());
    for (name, files, lost) in [
        ("empty", &[][..], false),
        ("sp.a", &[("sp.a", "x")], true),
        ("sp.b", &[("sp.b", "")], true),
        ("an epoch line", &[("epochs.tsv", &*with_epoch)], true),
        ("a life line", &[("epochs.tsv", &*life)], false),
        ("a partial epoch line", &[("epochs.tsv", &*partial)], false),
        ("an unfinished stream", &[("ingress.bin", "x"), ("ingress.bin.tmp", "x"), ("ingress.manifest.tmp", "x")], false),
        ("a manifest beside everything", &[("ingress.manifest", "m"), ("sp.a", "x"), ("epochs.tsv", &*with_epoch)], false),
    ] {
        let dir = scratch("guard-stream");
        for (f, text) in files {
            std::fs::write(dir.join(f), text).unwrap();
        }
        let before = tree(&dir);
        let got = run_cmd::guard_stream(&dir).map_err(|e| (e.exit, e.code));
        assert_eq!(got, if lost { Err((65, Some("CARD-E-STREAM-LOST"))) } else { Ok(()) }, "{name}");
        assert_eq!(tree(&dir), before, "{name}");
    }
}

// @spec NC-GYM-CARD-PROOF-023, NC-GYM-CARD-PROOF-055, NC-GYM-CARD-PROOF-056, NC-GYM-CARD-PROOF-065, NC-GYM-CARD-PROOF-485
#[test]
fn an_epoch_line_without_an_image_is_refused_and_sinks_without_an_epoch_line_are_not() {
    let life = "format 1\nlife\t0\t0\t0\n".to_owned();
    let with_epoch = format!("{life}{}", epoch_text("closed", 0, 1));
    let foreign = with_epoch.replace("format 1", "format 2");
    for (name, tsv, files, want) in [
        ("nothing", None, &[][..], None),
        ("sinks alone", None, &["egress.bin", "dlq.bin"], None),
        ("sinks and a life", Some(&life), &["egress.bin", "dlq.bin"], None),
        ("an epoch and sp.a", Some(&with_epoch), &["sp.a"], None),
        ("an epoch and sp.b", Some(&with_epoch), &["sp.b"], None),
        ("an epoch and no image", Some(&with_epoch), &["egress.bin", "sp.a.tmp"], Some("CARD-E-IMAGES-LOST")),
        ("another format", Some(&foreign), &["sp.a", "sp.b"], Some("CARD-E-EVIDENCE")),
    ] {
        let dir = scratch("guard-images");
        for f in files {
            std::fs::write(dir.join(f), [0; 256]).unwrap();
        }
        if let Some(text) = tsv {
            std::fs::write(dir.join("epochs.tsv"), text).unwrap();
        }
        let before = tree(&dir);
        match (run_cmd::guard_images(&dir), want) {
            (Ok(()), None) => {}
            (Err(e), Some(name)) => {
                assert_eq!((e.exit, e.code), (65, Some(name)));
                if name == "CARD-E-IMAGES-LOST" {
                    for part in ["sp.a", "sp.b", "card-year run --fresh"] {
                        assert!(e.message.contains(part), "{part} is missing from: {}", e.message);
                    }
                }
            }
            (got, _) => panic!("{name}: {got:?}"),
        }
        assert_eq!(tree(&dir), before, "{name}");
    }
}

fn mutated(kinds: &[(&str, u32)], seed: u64) -> Derivation {
    let request = MutationRequest { seed, kinds: kinds.iter().map(|(k, n)| (k.to_string(), *n)).collect() };
    Derivation::Mutated { base_ingress_sha256: [1; 32], request, applied: vec![] }
}

fn edited(base_kind: Kind) -> Derivation {
    Derivation::Edited { base_ingress_sha256: [1; 32], base_kind, label: "test".into() }
}

fn small(checkpoints: u64, derivation: Derivation) -> Manifest {
    manifest(small_params(8), checkpoints, derivation, &[0; 1_280])
}

// @spec NC-GYM-CARD-PROOF-047, NC-GYM-CARD-PROOF-048, NC-GYM-CARD-PROOF-485
#[test]
fn flags_must_ask_for_the_parameters_and_the_kind_of_the_manifest_or_for_nothing() {
    let params = |p| WorldChoice::Params { name: "slice".into(), params: p };
    let mut other = small_params(8);
    other.prompt_max_s = 601;
    for (choice, derivation, agrees) in [
        (WorldChoice::Unspecified, Derivation::None, true),
        (WorldChoice::Unspecified, mutated(&[("drop_leg", 1)], 1), true),
        (WorldChoice::Unspecified, edited(Kind::WellFormed), true),
        (params(small_params(8)), Derivation::None, true),
        (params(other), Derivation::None, false),
        (params(small_params(9)), Derivation::None, false),
        (params(small_params(8)), mutated(&[("drop_leg", 1)], 1), false),
        (params(small_params(8)), edited(Kind::WellFormed), false),
    ] {
        let got = run_cmd::check_choice(&choice, &small(9, derivation.clone())).map_err(|e| (e.exit, e.code));
        assert_eq!(got, if agrees { Ok(()) } else { Err((65, Some("CARD-E-STREAM-DIFFERS"))) }, "{choice:?} on {derivation:?}");
    }
}

// The mutation lines, not only the parameters and the kind.
// @spec NC-GYM-CARD-PROOF-048, NC-GYM-CARD-PROOF-485
#[test]
fn a_fixture_names_a_mutated_stream_only_by_the_same_seed_kinds_and_counts() {
    let f = nc_gym_card::proof::fixtures::fixture("hostile-short").unwrap();
    let request = f.mutations.clone().unwrap();
    let check = |request: MutationRequest| {
        let derivation = Derivation::Mutated { base_ingress_sha256: [1; 32], request, applied: vec![] };
        let m = manifest(f.params.clone(), 9, derivation, &[0; 1_280]);
        run_cmd::check_choice(&WorldChoice::Fixture("hostile-short".into()), &m).map_err(|e| (e.exit, e.code))
    };
    assert_eq!(check(request.clone()), Ok(()));
    let mut reordered = request.clone();
    reordered.kinds.reverse();
    assert_eq!(check(reordered), Ok(()), "the lines are in table order whatever the order of the request");
    let differs = Err((65, Some("CARD-E-STREAM-DIFFERS")));
    assert_eq!(check(MutationRequest { seed: 2, ..request.clone() }), differs, "another seed");
    let mut more = request.clone();
    more.kinds[3].1 += 1;
    assert_eq!(check(more), differs, "another count");
    let mut fewer = request;
    fewer.kinds.pop();
    assert_eq!(check(fewer), differs, "one kind missing");
}

// ---- what `start` is told to expect ----

fn prediction(barriers: &[(u64, u64)], egress: u64, dead: u64) -> Prediction {
    Prediction {
        barriers: barriers.iter().map(|&(position, epoch_id)| Barrier { position, epoch_id }).collect(),
        egress: (0..egress).collect(),
        dead_letters: (0..dead).map(|i| (i, DeadLetter { reason: 11, op_index: 0 })).collect(),
        ticks: vec![],
        records: 100,
    }
}

fn values(e: Expected) -> (Option<u64>, Option<u64>, Option<u64>) {
    (e.last_epoch, e.egress_records, e.dead_letters)
}

// The manifest promises 17 approvals and 9 CHECKPOINTs; the oracle says 5, 2 and a last epoch 7.
// @spec NC-GYM-CARD-PROOF-050, NC-GYM-CARD-PROOF-052, NC-GYM-CARD-PROOF-053
#[test]
fn a_well_formed_stream_expects_the_manifests_numbers_and_a_mutated_one_the_oracles() {
    let oracle = prediction(&[(10, 1), (20, 3), (30, 7)], 5, 2);
    let expected = |m: &Manifest, p| run_cmd::expected(m, p).map(values);
    assert_eq!(expected(&small(9, Derivation::None), None).unwrap(), (Some(9), Some(17), Some(0)));
    assert_eq!(expected(&small(9, Derivation::None), Some(&oracle)).unwrap(), (Some(9), Some(17), Some(0)));
    let mutated = small(9, mutated(&[("drop_leg", 1)], 1));
    assert_eq!(expected(&mutated, Some(&oracle)).unwrap(), (Some(7), Some(5), Some(2)));
    assert!(run_cmd::expected(&mutated, None).is_err(), "a missing prediction is not an expectation left out");
}

// The range has 8 days, so a well-formed stream over it has 9 CHECKPOINTs.
// @spec NC-GYM-CARD-PROOF-051, NC-GYM-CARD-PROOF-052, NC-GYM-CARD-PROOF-053, NC-GYM-CARD-PROOF-067
#[test]
fn an_edited_stream_keeps_the_promise_of_a_well_formed_base_only_while_its_count_is_one() {
    let oracle = prediction(&[(10, 1), (20, 3), (30, 7)], 5, 2);
    for (checkpoints, derivation, last, promised) in [
        (9, edited(Kind::WellFormed), 9, Some(9)),
        (8, edited(Kind::WellFormed), 7, None),
        (10, edited(Kind::WellFormed), 7, None),
        (9, edited(Kind::Mutated), 7, None),
    ] {
        let m = small(checkpoints, derivation);
        assert_eq!(values(run_cmd::expected(&m, Some(&oracle)).unwrap()), (Some(last), Some(5), Some(2)), "{checkpoints} {:?}", m.derivation);
        assert_eq!(run_cmd::promised_barriers(&m), promised, "{checkpoints} {:?}", m.derivation);
    }
    assert_eq!(run_cmd::promised_barriers(&small(9, Derivation::None)), Some(9));
    assert_eq!(run_cmd::promised_barriers(&small(9, mutated(&[("drop_leg", 1)], 1))), None);
}

// ---- kept images ----

fn barriers(ids: &[u64]) -> Vec<Barrier> {
    ids.iter().map(|&epoch_id| Barrier { position: 10 * epoch_id - 1, epoch_id }).collect()
}

// @spec NC-GYM-CARD-PROOF-030, NC-GYM-CARD-PROOF-031, NC-GYM-CARD-PROOF-422
#[test]
fn kept_images_are_selected_by_epoch_id_and_an_id_that_is_no_barrier_is_refused() {
    let list = barriers(&[1, 3, 7]);
    let select = |s| run_cmd::select_images(&s, &list).map_err(|e| e.exit);
    assert_eq!(select(EpochSelection::All), Ok(vec![1, 3, 7]));
    assert_eq!(select(EpochSelection::Ids(vec![7, 1])), Ok(vec![1, 7]));
    // 2 is a position in the list and no epoch id.
    for missing in [2, 0, 8] {
        assert_eq!(select(EpochSelection::Ids(vec![1, missing])), Err(64), "{missing}");
    }
}

// @spec NC-GYM-CARD-PROOF-424
#[test]
fn the_images_kept_are_the_selected_ones_with_a_file() {
    let dir = scratch("kept");
    assert_eq!(run_cmd::kept_images(&dir, &[1, 3]), 0);
    std::fs::create_dir(dir.join("images")).unwrap();
    for f in ["epoch-1.img", "epoch-7.img", "epoch-3.img.tmp"] {
        std::fs::write(dir.join("images").join(f), b"x").unwrap();
    }
    assert_eq!(run_cmd::kept_images(&dir, &[1, 3]), 1);
    assert_eq!(rundir::image_path(&dir, 1), dir.join("images/epoch-1.img"));
}

// ---- the checks after `start` ----

fn report(stop: StopReason) -> RunReport {
    RunReport { records_in: 100, records_out: 40, records_dlq: 7, records_dropped: 41, records_control: 12, epochs_committed: 2, last_epoch: 7, stop }
}

fn lines(ids: &[u64]) -> Vec<EpochLine> {
    ids.iter().map(|&e| epoch_line(Mark::Closed, 0, e)).collect()
}

/// Runs the checks on findings that hold, after one change, and returns the texts of those that failed.
fn failures(change: impl for<'a> FnOnce(&mut Findings<'a>, &'a Changed)) -> Vec<String> {
    let base = Changed::default();
    let (list, report, committed) = (barriers(&[1, 3, 7]), report(StopReason::EndOfStream), lines(&[1, 3, 7]));
    let epochs = Epochs { lives: vec![], applied: vec![], epochs: committed.clone() };
    let mut f = Findings {
        barriers: &list,
        promised: None,
        resume: ResumePoint { resumed: false, epoch: 0, first_record: 0 },
        report: &report,
        committed: &committed,
        export: Some((40, 7)),
        sinks: (40, 7),
        epochs: &epochs,
    };
    change(&mut f, &base);
    run_cmd::check_findings(&f)
}

/// Values a change may point the findings at.
struct Changed {
    none: Vec<EpochLine>,
    late: Vec<EpochLine>,
    gap: Vec<EpochLine>,
    order: Vec<EpochLine>,
    foreign: Vec<EpochLine>,
    early: Vec<EpochLine>,
    stopped: RunReport,
    lost: RunReport,
}

impl Default for Changed {
    fn default() -> Changed {
        Changed {
            none: vec![],
            late: lines(&[3, 7]),
            gap: lines(&[1, 7]),
            order: lines(&[3, 1, 7]),
            foreign: lines(&[1, 3, 7, 8]),
            early: lines(&[1, 3]),
            stopped: report(StopReason::StopAtEpoch(3)),
            lost: RunReport { records_dropped: 40, ..report(StopReason::EndOfStream) },
        }
    }
}

fn from_epoch_1() -> ResumePoint {
    ResumePoint { resumed: true, epoch: 1, first_record: 10 }
}

// @spec NC-GYM-CARD-PROOF-066
#[test]
fn the_epochs_committed_must_be_the_barriers_after_the_resume_point() {
    assert_eq!(failures(|_, _| ()), Vec::<String>::new());
    assert!(failures(|f, c| (f.resume, f.committed) = (from_epoch_1(), &c.late)).is_empty());
    assert!(failures(|f, c| (f.resume, f.committed) = (ResumePoint { resumed: true, epoch: 7, first_record: 70 }, &c.none)).is_empty());
    assert!(failures(|f, c| (f.report, f.committed) = (&c.stopped, &c.early)).is_empty(), "up to the epoch it stopped at");
    let wrong: [(&str, Vec<String>); 7] = [
        ("one missing at the start", failures(|f, c| f.committed = &c.late)),
        ("one missing in the middle", failures(|f, c| f.committed = &c.gap)),
        ("one missing at the end", failures(|f, c| f.committed = &c.early)),
        ("another order", failures(|f, c| f.committed = &c.order)),
        ("one that is no barrier", failures(|f, c| f.committed = &c.foreign)),
        ("one from before the resume point", failures(|f, _| f.resume = from_epoch_1())),
        ("one after the epoch it stopped at", failures(|f, c| f.report = &c.stopped)),
    ];
    for (name, texts) in wrong {
        assert_eq!(texts.len(), 1, "{name}: {texts:?}");
        assert!(texts[0].contains("epoch"), "{name}: {texts:?}");
    }
}

/// Requires one failed check, whose text holds every one of these values.
fn one_failure_with(texts: Vec<String>, parts: &[&str]) {
    assert_eq!(texts.len(), 1, "{texts:?}");
    for part in parts {
        assert!(texts[0].contains(part), "{part} is missing from: {}", texts[0]);
    }
}

// @spec NC-GYM-CARD-PROOF-067
#[test]
fn a_barrier_list_shorter_or_longer_than_promised_fails() {
    assert!(failures(|f, _| f.promised = Some(3)).is_empty());
    one_failure_with(failures(|f, _| f.promised = Some(4)), &["4", "3"]);
    one_failure_with(failures(|f, _| f.promised = Some(2)), &["2", "3"]);
}

// @spec NC-GYM-CARD-PROOF-068
#[test]
fn records_in_must_equal_the_sum_of_the_four_fates() {
    one_failure_with(failures(|f, c| f.report = &c.lost), &["100", "99"]);
}

// @spec NC-GYM-CARD-PROOF-069
#[test]
fn the_exports_sink_offsets_must_equal_the_record_counts_of_the_files() {
    one_failure_with(failures(|f, _| f.sinks = (41, 7)), &["40", "41"]);
    one_failure_with(failures(|f, _| f.sinks = (40, 6)), &["7", "6"]);
    one_failure_with(failures(|f, _| f.export = Some((39, 7))), &["39", "40"]);
}

// @spec NC-GYM-CARD-PROOF-070
#[test]
fn two_lines_of_one_epoch_must_agree_in_every_field_but_the_mark_and_the_life() {
    let line = epoch_line(Mark::Closed, 0, 3);
    let differ: [(&str, fn(&mut EpochLine)); 5] = [
        ("ingress", |l| l.ingress += 1),
        ("egress", |l| l.egress += 1),
        ("dlq", |l| l.dlq += 1),
        ("state_root", |l| l.state_root[31] ^= 1),
        ("header", |l| l.header[127] ^= 1),
    ];
    let list = barriers(&[1, 3, 7]);
    let committed = lines(&[1, 3, 7]);
    let report = report(StopReason::EndOfStream);
    let check = |second: EpochLine| {
        let mut epochs = Epochs { lives: vec![], applied: vec![], epochs: committed.clone() };
        // Beside a line that agrees, so a comparison of neighbours alone would miss it.
        epochs.epochs.push(epoch_line(Mark::Restored, 1, 3));
        epochs.epochs.push(epoch_line(Mark::Closed, 1, 7));
        epochs.epochs.push(second);
        run_cmd::check_findings(&Findings {
            barriers: &list,
            promised: None,
            resume: ResumePoint { resumed: false, epoch: 0, first_record: 0 },
            report: &report,
            committed: &committed,
            export: Some((40, 7)),
            sinks: (40, 7),
            epochs: &epochs,
        })
    };
    let agreeing = EpochLine { mark: Mark::Restored, life: 5, ..line.clone() };
    assert!(line.same_epoch_state(&agreeing));
    assert!(check(agreeing).is_empty());
    for (field, change) in differ {
        let mut other = EpochLine { life: 2, ..line.clone() };
        change(&mut other);
        assert!(!line.same_epoch_state(&other), "{field}");
        let texts = check(other);
        assert_eq!(texts.len(), 1, "{field}: {texts:?}");
        assert!(texts[0].contains("epoch 3"), "{field}: {texts:?}");
    }
}

// The sources, since a pipeline built beside `start` could behave the same on every directory a test has.
// @spec NC-GYM-CARD-PROOF-049
#[test]
fn the_source_of_run_calls_start_and_no_source_of_the_lane_builds_a_pipeline_of_its_own() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/proof");
    let mut own = Vec::new();
    let mut directories = vec![root.clone()];
    while let Some(d) = directories.pop() {
        for entry in std::fs::read_dir(d).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                directories.push(path);
                continue;
            }
            let source = std::fs::read_to_string(&path).unwrap();
            if source.starts_with("// lane: proof-core\n") {
                own.push((path, source.lines().map(|l| l.split("//").next().unwrap()).collect::<Vec<_>>().join("\n")));
            }
        }
    }
    assert!(own.len() >= 14, "{} files", own.len());
    for (path, code) in &own {
        let words: Vec<&str> = code.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').collect();
        for word in ["assemble", "Pipeline", "PipelineBuilder", "create_sinks"] {
            assert!(!words.contains(&word), "{} names {word}", path.display());
        }
    }
    let run = &own.iter().find(|(path, _)| *path == root.join("run_cmd.rs")).unwrap().1;
    assert!(run.contains(" start(") || run.contains("::start("), "run_cmd.rs calls `start`");
}

// ---- attack over several suites ----

/// Runs suites with a runner that ends each as told and prints `report <suite>`. Returns the suites run in order,
/// the text printed, and how the command ended.
fn attack_ending(suites: &[Suite], mut ends: Vec<Result<CommandEnd, ProofError>>) -> (Vec<Suite>, String, Result<CommandEnd, ProofError>) {
    let args = AttackArgs { suites: suites.to_vec(), scale: Scale::Fast, record: false, case: None };
    let (mut ran, mut out) = (Vec::new(), Vec::new());
    let end = attack_with(&args, &mut out, &mut |suite| {
        ran.push(suite);
        let end = ends.remove(0);
        SuiteEnd { report: end.is_ok().then(|| format!("report {}\n", suite.name())), end }
    });
    (ran, String::from_utf8(out).unwrap(), end)
}

const THREE: [Suite; 3] = [Suite::Sim, Suite::Kills, Suite::Matrix];

fn failed(what: &str) -> CommandEnd {
    CommandEnd { failed: vec![what.into()], unavailable: vec![] }
}

fn not_done(what: &str) -> CommandEnd {
    CommandEnd { failed: vec![], unavailable: vec![what.into()] }
}

// @spec NC-GYM-CARD-PROOF-410
#[test]
fn every_suite_asked_for_runs_in_order_also_after_one_that_did_not_pass() {
    let pass = CommandEnd::default;
    for (second, exit) in [(pass(), 0), (failed("kills"), 1), (not_done("kills"), 2)] {
        let (ran, out, end) = attack_ending(&THREE, vec![Ok(pass()), Ok(second.clone()), Ok(pass())]);
        assert_eq!(ran, THREE, "{second:?}");
        assert_eq!(out, "report sim\nreport kills\nreport matrix\n", "{second:?}");
        assert_eq!(end.as_ref().map(CommandEnd::exit_code), Ok(exit));
        assert_eq!(end, Ok(second));
    }
    // The ends of all suites count, not that of the last or the first.
    let (_, _, end) = attack_ending(&THREE, vec![Ok(failed("sim")), Ok(not_done("kills")), Ok(failed("matrix"))]);
    assert_eq!(end, Ok(CommandEnd { failed: vec!["sim".into(), "matrix".into()], unavailable: vec!["kills".into()] }));
    // `all`: each of its suites once, whatever the others do.
    let all = Suite::ALL_IN_PROCESS;
    let (ran, out, end) = attack_ending(&all, all.iter().map(|s| Ok(failed(s.name()))).collect());
    assert_eq!((&ran[..], out.lines().count()), (&all[..], all.len()));
    assert_eq!(end.unwrap().failed, all.map(Suite::name).map(String::from));
}

// @spec NC-GYM-CARD-PROOF-410, NC-GYM-CARD-PROOF-016, NC-GYM-CARD-PROOF-419
#[test]
fn a_suite_that_ends_with_an_error_is_named_and_the_suites_after_it_still_run() {
    let error = |message: &str| ProofError { exit: 74, code: Some("NC-E-IO"), message: message.into() };
    let (ran, out, end) = attack_ending(&THREE, vec![Ok(CommandEnd::default()), Err(error("disk full")), Ok(CommandEnd::default())]);
    assert_eq!(ran, THREE);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!((lines.len(), lines[0], lines[2]), (3, "report sim", "report matrix"), "{out}");
    assert!(["kills", "NC-E-IO", "disk full"].iter().all(|part| lines[1].contains(part)), "{out}");
    let e = end.unwrap_err();
    assert_eq!((e.exit, e.code), (74, Some("NC-E-IO")));
    assert!(e.message.contains("kills") && e.message.contains("disk full"), "{e}");
    // The first error is the one that ends the command, also after a failed check, and no later one replaces it.
    let last = ProofError { exit: 65, code: Some("CARD-E-IMAGE-FOREIGN"), message: "other".into() };
    let (ran, out, end) = attack_ending(&THREE, vec![Ok(failed("sim")), Err(error("disk full")), Err(last)]);
    assert_eq!((ran.len(), out.lines().count()), (3, 3), "{out}");
    assert_eq!(end.unwrap_err().exit, 74);
}

/// A suite with one short case, as a command.
const ONE_CASE: [&str; 6] = ["attack", "determinism", "--scale", "fast", "--case", "stream-repeats"];

// @spec NC-GYM-CARD-PROOF-749
#[test]
fn a_suite_whose_lock_is_held_is_not_run_and_its_scratch_directory_is_left_alone() {
    let cwd = scratch("attack-locked");
    let tmp = cwd.join("target/tmp");
    std::fs::create_dir_all(tmp.join("attack-determinism/case")).unwrap();
    std::fs::write(tmp.join("attack-determinism/case/sp.a"), b"of the other command").unwrap();
    let before = tree(&tmp.join("attack-determinism"));
    let lock = hold(&tmp.join("attack-determinism.lock"));
    let e = card_year(&cwd, &ONE_CASE);
    assert_eq!((e.code, &e.out[..]), (Some(2), ""), "{e:?}");
    let not_done: Vec<&str> = e.err.lines().filter(|l| l.starts_with("not done: ")).collect();
    assert!(not_done.len() == 1 && not_done[0].contains("determinism") && not_done[0].contains("target/tmp/attack-determinism.lock"), "{e:?}");
    assert_eq!(tree(&tmp.join("attack-determinism")), before);
    // The lock of one suite stops no other.
    drop(lock);
    let _other = hold(&tmp.join("attack-matrix.lock"));
    let e = card_year(&cwd, &ONE_CASE);
    assert_eq!(e.code, Some(0), "{e:?}");
    assert!(!tmp.join("attack-determinism/case").exists(), "emptied once the lock is free");
}

// @spec NC-GYM-CARD-PROOF-748, NC-GYM-CARD-PROOF-749
#[test]
fn a_second_attack_in_the_same_directory_leaves_the_first_to_finish() {
    let cwd = scratch("attack-twice");
    let scratch_dir = cwd.join("target/tmp/attack-determinism");
    let mut first = std::process::Command::new(EXE).args(ONE_CASE).current_dir(&cwd).stdout(std::process::Stdio::null()).spawn().unwrap();
    // The first case has made something: the directory was emptied before.
    while std::fs::read_dir(&scratch_dir).map_or(true, |mut found| found.next().is_none()) {
        assert!(first.try_wait().unwrap().is_none(), "ended without a file in its scratch directory");
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    let second = card_year(&cwd, &ONE_CASE);
    let status = first.wait().unwrap();
    assert_eq!((second.code, status.code()), (Some(2), Some(0)), "{second:?}");
    assert!(!is_held(&cwd.join("target/tmp/attack-determinism.lock")), "released at the end");
}

/// `attack determinism` for one case, waiting at most `wait` seconds for others.
fn replay(cwd: &Path, id: &str, wait: &str) -> Ended {
    finish(Command::new(EXE).args(["attack", "determinism", "--scale", "fast", "--case", id]).current_dir(cwd).env("CARD_YEAR_WAIT_S", wait))
}

/// A directory with `target/tmp/` in it, and that one.
fn attack_directory(name: &str) -> (PathBuf, PathBuf) {
    let cwd = scratch(name);
    let tmp = cwd.join("target/tmp");
    std::fs::create_dir_all(&tmp).unwrap();
    (cwd, tmp)
}

/// Puts a file with this text below `target/tmp/`.
fn put(tmp: &Path, path: &str, text: &str) {
    let path = tmp.join(path);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// The directories in `target/tmp/`.
fn directories(tmp: &Path) -> Vec<String> {
    let found = std::fs::read_dir(tmp).unwrap().map(|e| e.unwrap()).filter(|e| e.path().is_dir());
    let mut names: Vec<String> = found.map(|e| e.file_name().into_string().unwrap()).collect();
    names.sort();
    names
}

// @spec NC-GYM-CARD-PROOF-976
#[test]
fn a_mistyped_case_removes_nothing_of_any_suite() {
    for suite in Suite::ALL_IN_PROCESS.into_iter().chain([Suite::External]).map(Suite::name) {
        let (cwd, tmp) = attack_directory(&format!("typo-{suite}"));
        let mistyped = || card_year(&cwd, &["attack", suite, "--scale", "fast", "--case", "nope"]);
        let e = mistyped();
        assert_eq!(e.code, Some(64), "{suite}: {e:?}");
        assert!(directories(&tmp).is_empty(), "{suite} left {:?}", directories(&tmp));
        put(&tmp, &format!("attack-{suite}/case/egress.bin"), "evidence");
        let before = tree(&tmp.join(format!("attack-{suite}")));
        let e = mistyped();
        assert_eq!(e.code, Some(64), "{suite}: {e:?}");
        assert_eq!(tree(&tmp.join(format!("attack-{suite}"))), before, "{suite}");
        assert_eq!(directories(&tmp), [format!("attack-{suite}")]);
    }
}

// @spec NC-GYM-CARD-PROOF-976, NC-GYM-CARD-PROOF-977
#[test]
fn whatever_moment_a_replay_was_killed_at_the_older_or_the_newer_evidence_is_whole_after_a_refusal() {
    let only = |tmp: &Path, text: &str| {
        assert_eq!(directories(tmp), ["attack-determinism"]);
        assert_eq!(tree(&tmp.join("attack-determinism")).into_values().flatten().collect::<Vec<_>>(), [text.as_bytes().to_vec()]);
    };
    // Killed while the case ran.
    let (cwd, tmp) = attack_directory("killed-replay");
    put(&tmp, "attack-determinism.before/case/sp.a", "older");
    put(&tmp, "attack-determinism/case/sp.a", "half");
    assert_eq!(replay(&cwd, "nope", "60").code, Some(64));
    only(&tmp, "older");
    // Killed after the case ended, while the older evidence was being removed.
    let (cwd, tmp) = attack_directory("killed-removal");
    put(&tmp, "attack-determinism.rubbish/case/sp.a", "half removed");
    put(&tmp, "attack-determinism/case/sp.a", "newer");
    assert_eq!(replay(&cwd, "nope", "60").code, Some(64));
    only(&tmp, "newer");
    // A case that runs takes the place of all of it.
    put(&tmp, "attack-determinism.before/case/sp.a", "older");
    put(&tmp, "attack-determinism.rubbish/case/sp.a", "half removed");
    assert_eq!(replay(&cwd, "stream-repeats", "60").code, Some(0));
    assert_eq!(directories(&tmp), ["attack-determinism"]);
    assert!(!tmp.join("attack-determinism/case").exists());
}

// @spec NC-GYM-CARD-PROOF-975
#[test]
fn a_suite_whose_scratch_directory_something_still_works_in_is_not_run_and_nothing_is_touched() {
    for held in ["attack-determinism.processes.lock", "attack-determinism/a/killed/life.lock", "attack-determinism/a/lock", "attack-determinism/a/b/c/command.lock"] {
        let (cwd, tmp) = attack_directory("in-use");
        put(&tmp, "attack-determinism/a/sp.a", "of a process");
        put(&tmp, held, "");
        let before = tree(&tmp.join("attack-determinism"));
        let lock = hold(&tmp.join(held));
        for id in ["stream-repeats", "nope"] {
            let e = replay(&cwd, id, "1");
            assert_eq!((e.code, &e.out[..]), (Some(2), ""), "{held}: {e:?}");
            assert!(e.err.contains("not done: ") && e.err.contains(held), "{held}: {e:?}");
            assert_eq!(tree(&tmp.join("attack-determinism")), before, "{held}");
        }
        drop(lock);
        let e = replay(&cwd, "stream-repeats", "1");
        assert_eq!(e.code, Some(0), "{held}: {e:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-975, NC-GYM-CARD-PROOF-979
#[test]
fn a_process_that_outlives_a_killed_attack_keeps_the_next_one_out_until_it_is_gone() {
    let (cwd, tmp) = attack_directory("outlived");
    let mut command = Command::new(EXE);
    command.args(["attack", "determinism", "--scale", "fast", "--case", "runs-agree:short"]).current_dir(&cwd);
    let mut attack = command.stdout(std::process::Stdio::null()).spawn().unwrap();
    let lock = tmp.join("attack-determinism.processes.lock");
    // The children of the command, by the parent's id in their `stat`.
    let parent = attack.id().to_string();
    let child = || {
        let ids = std::fs::read_dir("/proc").unwrap().filter_map(|e| e.unwrap().file_name().to_str()?.parse::<u32>().ok());
        ids.into_iter().find(|pid| {
            let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
            stat.rsplit_once(") ").and_then(|(_, rest)| rest.split(' ').nth(1)) == Some(&parent)
        })
    };
    // A process may be gone by then.
    let signal = |pid: u32, name: &str| drop(Command::new("kill").args(["-s", name, &pid.to_string()]).output().unwrap());
    let stopped = |pid: u32| std::fs::read_to_string(format!("/proc/{pid}/stat")).is_ok_and(|s| s.contains(") T "));
    let child = loop {
        let Some(pid) = child() else {
            assert!(attack.try_wait().unwrap().is_none(), "the suite ended before a process of it was caught");
            continue;
        };
        signal(pid, "STOP");
        std::thread::sleep(std::time::Duration::from_millis(50));
        let runs = std::fs::read(format!("/proc/{pid}/cmdline")).is_ok_and(|line| line.split(|b| *b == 0).any(|word| word == b"run"));
        if stopped(pid) && runs {
            break pid;
        }
        signal(pid, "CONT");
    };
    let input = std::fs::read_link(format!("/proc/{child}/fd/0")).unwrap();
    // When the parent of a stopped process dies, the kernel wakes the process and hangs it up, unless its group has a
    // member whose parent is still there. This child is one.
    let mut companion = Command::new("sleep").arg("600").process_group(child as i32).spawn().unwrap();
    attack.kill().unwrap();
    attack.wait().unwrap();
    let kept_out = replay(&cwd, "stream-repeats", "1");
    signal(child, "KILL");
    companion.kill().unwrap();
    companion.wait().unwrap();
    assert_eq!(input, lock.canonicalize().unwrap_or_default());
    assert_eq!(kept_out.code, Some(2), "{kept_out:?}");
    let e = replay(&cwd, "stream-repeats", "60");
    assert_eq!(e.code, Some(0), "{e:?}");
}

// @spec NC-GYM-CARD-PROOF-972, NC-GYM-CARD-PROOF-973
#[test]
fn a_suite_that_cannot_get_at_the_results_file_prints_its_report_and_exits_75() {
    let (cwd, _) = attack_directory("results-held");
    let results = cwd.join("gym/card-year");
    std::fs::create_dir_all(&results).unwrap();
    std::fs::write(results.join("RESULTS.md"), "# Results\n").unwrap();
    let directory = std::fs::File::open(&results).unwrap();
    directory.try_lock().unwrap();
    let e = finish(Command::new(EXE).args(["attack", "determinism", "--scale", "fast", "--record"]).current_dir(&cwd).env("CARD_YEAR_WAIT_S", "1"));
    assert_eq!(e.code, Some(75), "{e:?}");
    assert!(e.out.contains("suite determinism, scale fast: ") && e.err.contains("CARD-E-LOCKED") && e.err.contains("gym/card-year"), "{e:?}");
    assert_eq!(std::fs::read_to_string(results.join("RESULTS.md")).unwrap(), "# Results\n");
    assert_eq!(std::fs::read_dir(&results).unwrap().count(), 1);
}

// @spec NC-GYM-CARD-PROOF-976
#[test]
fn a_variable_that_cannot_be_read_refuses_the_command_before_the_evidence_is_touched() {
    let (cwd, tmp) = attack_directory("bad-variable");
    put(&tmp, "attack-determinism/case/egress.bin", "evidence");
    let before = tree(&tmp.join("attack-determinism"));
    for variable in ["NC_CONFORMANCE_TIMEOUT_S", "CARD_YEAR_WAIT_S"] {
        let case = ["attack", "determinism", "--scale", "fast", "--case", "runs-agree:short"];
        for args in [&case[..], &case[..4]] {
            let e = finish(Command::new(EXE).args(args).current_dir(&cwd).env(variable, "abc"));
            assert_eq!((e.code, tree(&tmp.join("attack-determinism")) == before), (Some(64), true), "{variable} {args:?}: {e:?}");
            assert!(e.err.contains(variable), "{e:?}");
        }
    }
}
