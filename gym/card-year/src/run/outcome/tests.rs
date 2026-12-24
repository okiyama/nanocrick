// lane: run-start
use super::*;
use nanocrick::savepoint::{image, CommitHeader};
use nanocrick::StateTable;
use std::path::PathBuf;
use EndValue::{NoImage, Number};

/// A clean run of a stream of 100 records, resumed at record 40.
fn report() -> RunReport {
    RunReport {
        records_in: 60,
        records_out: 7,
        records_dlq: 2,
        records_dropped: 41,
        records_control: 10,
        epochs_committed: 3,
        last_epoch: 5,
        stop: StopReason::EndOfStream,
    }
}

const RESUME: ResumePoint = ResumePoint { resumed: true, epoch: 2, first_record: 40 };
const FACTS: EndFacts = EndFacts { ingress_records: 100, last_commit: Some(99), egress_records: 11, dead_letters: 4 };
const ALL: Expected = Expected { last_epoch: Some(5), egress_records: Some(11), dead_letters: Some(4) };
const NONE: Expected = Expected { last_epoch: None, egress_records: None, dead_letters: None };

fn stop_at(epoch: u64) -> Options {
    Options { stop_at_epoch: Some(epoch), ..Options::default() }
}

fn failed(check: EndCheck, required: EndValue, found: EndValue) -> FailedCheck {
    FailedCheck { check, required, found }
}

fn only(check: EndCheck, required: EndValue, found: EndValue) -> Verdict {
    Verdict::Fail(vec![failed(check, required, found)])
}

// @spec NC-GYM-CARD-ENGINE-RUN-131
#[test]
fn a_run_that_meets_every_check_passes_with_and_without_expectations() {
    assert_eq!(judge(&Options::default(), &ALL, &report(), &RESUME, &FACTS), Verdict::Pass);
    assert_eq!(judge(&Options::default(), &NONE, &report(), &RESUME, &FACTS), Verdict::Pass);
}

// @spec NC-GYM-CARD-ENGINE-RUN-080, NC-GYM-CARD-ENGINE-RUN-091
#[test]
fn a_run_that_stops_anywhere_but_at_end_of_stream_fails_the_stop_check() {
    for stop in [StopReason::EndOfInput, StopReason::StopAtEpoch(5), StopReason::Error] {
        let r = RunReport { stop, ..report() };
        let want = only(EndCheck::Stop, EndValue::Stop(StopReason::EndOfStream), EndValue::Stop(stop));
        assert_eq!(judge(&Options::default(), &ALL, &r, &RESUME, &FACTS), want);
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-081, NC-GYM-CARD-ENGINE-RUN-091
#[test]
fn records_before_the_first_one_plus_records_read_must_be_the_length_of_the_ingress() {
    for (records_in, found) in [(59, 99), (61, 101), (0, 40)] {
        let r = RunReport { records_in, ..report() };
        assert_eq!(judge(&Options::default(), &ALL, &r, &RESUME, &FACTS), only(EndCheck::RecordsRead, Number(100), Number(found)));
    }
    let fresh = ResumePoint { resumed: false, epoch: 0, first_record: 0 };
    assert_eq!(judge(&Options::default(), &ALL, &report(), &fresh, &FACTS), only(EndCheck::RecordsRead, Number(100), Number(60)));
}

// @spec NC-GYM-CARD-ENGINE-RUN-082, NC-GYM-CARD-ENGINE-RUN-091
#[test]
fn the_last_commit_must_cover_everything_before_the_final_end_of_stream() {
    for found in [0, 98, 100] {
        let facts = EndFacts { last_commit: Some(found), ..FACTS };
        assert_eq!(judge(&Options::default(), &ALL, &report(), &RESUME, &facts), only(EndCheck::LastCommit, Number(99), Number(found)));
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-083
#[test]
fn a_run_that_leaves_no_valid_image_fails_the_last_commit_check_once() {
    let facts = EndFacts { last_commit: None, ..FACTS };
    assert_eq!(judge(&Options::default(), &ALL, &report(), &RESUME, &facts), only(EndCheck::LastCommit, Number(99), NoImage));
}

// @spec NC-GYM-CARD-ENGINE-RUN-084, NC-GYM-CARD-ENGINE-RUN-091
#[test]
fn a_run_given_a_stop_epoch_must_stop_at_that_epoch_or_a_later_one() {
    let judged = |stop| judge(&stop_at(5), &ALL, &RunReport { stop, ..report() }, &RESUME, &FACTS);
    assert_eq!(judged(StopReason::StopAtEpoch(5)), Verdict::Pass);
    assert_eq!(judged(StopReason::StopAtEpoch(6)), Verdict::Pass);
    for stop in [StopReason::StopAtEpoch(4), StopReason::EndOfStream, StopReason::EndOfInput, StopReason::Error] {
        assert_eq!(judged(stop), only(EndCheck::Stop, EndValue::Stop(StopReason::StopAtEpoch(5)), EndValue::Stop(stop)));
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-085
#[test]
fn a_run_given_a_stop_epoch_is_not_asked_for_the_rest_of_the_stream_or_a_last_commit() {
    let r = RunReport { stop: StopReason::StopAtEpoch(5), records_in: 3, ..report() };
    for last_commit in [None, Some(43)] {
        assert_eq!(judge(&stop_at(5), &ALL, &r, &RESUME, &EndFacts { last_commit, ..FACTS }), Verdict::Pass);
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-086, NC-GYM-CARD-ENGINE-RUN-087, NC-GYM-CARD-ENGINE-RUN-088, NC-GYM-CARD-ENGINE-RUN-091
#[test]
fn each_expected_value_that_is_not_met_fails_its_own_check_in_a_full_run_and_in_a_stopped_one() {
    let cases = [
        (Expected { last_epoch: Some(6), ..ALL }, only(EndCheck::LastEpoch, Number(6), Number(5))),
        (Expected { last_epoch: Some(4), ..ALL }, only(EndCheck::LastEpoch, Number(4), Number(5))),
        (Expected { egress_records: Some(10), ..ALL }, only(EndCheck::EgressRecords, Number(10), Number(11))),
        (Expected { egress_records: Some(12), ..ALL }, only(EndCheck::EgressRecords, Number(12), Number(11))),
        (Expected { dead_letters: Some(3), ..ALL }, only(EndCheck::DeadLetters, Number(3), Number(4))),
        (Expected { dead_letters: Some(5), ..ALL }, only(EndCheck::DeadLetters, Number(5), Number(4))),
        (Expected { dead_letters: Some(0), ..NONE }, only(EndCheck::DeadLetters, Number(0), Number(4))),
    ];
    for (expected, want) in cases {
        assert_eq!(judge(&Options::default(), &expected, &report(), &RESUME, &FACTS), want);
        let stopped = RunReport { stop: StopReason::StopAtEpoch(5), ..report() };
        assert_eq!(judge(&stop_at(5), &expected, &stopped, &RESUME, &FACTS), want);
    }
}

/// A CHECKPOINT may name any later epoch; the engine then reports success and commits nothing more.
// @spec NC-GYM-CARD-ENGINE-RUN-086, NC-GYM-CARD-ENGINE-RUN-091
#[test]
fn a_last_epoch_forged_far_ahead_of_the_expected_one_fails_the_last_epoch_check() {
    for forged in [1 << 63, u64::MAX, 6] {
        let r = RunReport { last_epoch: forged, ..report() };
        assert_eq!(judge(&Options::default(), &ALL, &r, &RESUME, &FACTS), only(EndCheck::LastEpoch, Number(5), Number(forged)));
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-089
#[test]
fn a_value_that_is_not_expected_is_not_checked_whatever_was_found() {
    let r = RunReport { last_epoch: 77, ..report() };
    let facts = EndFacts { egress_records: 1_000, dead_letters: 1_000, ..FACTS };
    assert_eq!(judge(&Options::default(), &NONE, &r, &RESUME, &facts), Verdict::Pass);
}

// @spec NC-GYM-CARD-ENGINE-RUN-090, NC-GYM-CARD-ENGINE-RUN-130, NC-GYM-CARD-ENGINE-RUN-091
#[test]
fn a_run_that_fails_everything_lists_each_check_once_in_the_fixed_order() {
    let r = RunReport { stop: StopReason::EndOfInput, records_in: 10, last_epoch: 3, ..report() };
    let facts = EndFacts { last_commit: Some(45), ..FACTS };
    let expected = Expected { last_epoch: Some(5), egress_records: Some(12), dead_letters: Some(3) };
    let want = Verdict::Fail(vec![
        failed(EndCheck::Stop, EndValue::Stop(StopReason::EndOfStream), EndValue::Stop(StopReason::EndOfInput)),
        failed(EndCheck::RecordsRead, Number(100), Number(50)),
        failed(EndCheck::LastCommit, Number(99), Number(45)),
        failed(EndCheck::LastEpoch, Number(5), Number(3)),
        failed(EndCheck::EgressRecords, Number(12), Number(11)),
        failed(EndCheck::DeadLetters, Number(3), Number(4)),
    ]);
    assert_eq!(judge(&Options::default(), &expected, &r, &RESUME, &facts), want);
}

fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/run-start-unit")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn image_bytes(epoch_id: u64, ingress_record_offset: u64) -> Vec<u8> {
    let header = CommitHeader { epoch_id, ingress_record_offset, egress_record_offset: 0, dlq_record_offset: 0, barrier_timestamp_ns: 1, slab_write_offset: 0 };
    image(&StateTable::new(3), 0x8020, &header)
}

fn write_sinks(dir: &Path, egress: usize, dead: usize) {
    std::fs::write(dir.join("egress.bin"), vec![1u8; egress * 128]).unwrap();
    std::fs::write(dir.join("dlq.bin"), vec![2u8; dead * 128]).unwrap();
}

// @spec NC-GYM-CARD-ENGINE-RUN-082, NC-GYM-CARD-ENGINE-RUN-087, NC-GYM-CARD-ENGINE-RUN-088, NC-GYM-CARD-ENGINE-RUN-133
#[test]
fn the_facts_come_from_the_plain_files_and_the_image_with_the_greater_epoch_counts() {
    let dir = scratch("facts");
    write_sinks(&dir, 11, 4);
    for (a, b) in [((7, 70), (8, 99)), ((8, 99), (7, 70)), ((7, 70), (1 << 63, 99)), ((u64::MAX, 99), (7, 70))] {
        std::fs::write(dir.join("sp.a"), image_bytes(a.0, a.1)).unwrap();
        std::fs::write(dir.join("sp.b"), image_bytes(b.0, b.1)).unwrap();
        assert_eq!(read_end_facts(&dir, &Options::default(), &ALL, 100).unwrap(), FACTS);
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-082, NC-GYM-CARD-ENGINE-RUN-083
#[test]
fn an_image_that_is_not_valid_does_not_count_and_an_absent_one_is_no_failed_read() {
    let dir = scratch("images");
    write_sinks(&dir, 0, 0);
    let last_commit = || read_end_facts(&dir, &Options::default(), &NONE, 100).unwrap().last_commit;
    assert_eq!(last_commit(), None, "neither file exists");
    let mut torn = image_bytes(9, 99);
    torn[4_096] ^= 1;
    std::fs::write(dir.join("sp.b"), &torn).unwrap();
    assert_eq!(last_commit(), None, "the only file is damaged");
    std::fs::write(dir.join("sp.a"), image_bytes(4, 50)).unwrap();
    assert_eq!(last_commit(), Some(50), "the damaged file has the greater epoch");
}

// @spec NC-GYM-CARD-ENGINE-RUN-132
#[test]
fn a_file_the_end_checks_cannot_read_is_an_io_error() {
    let refused = |dir: &Path| {
        let e = read_end_facts(dir, &Options::default(), &ALL, 100).unwrap_err();
        assert_eq!((e.code, e.exit_code), ("NC-E-IO", 74), "{e}");
        e.detail
    };
    for sink in ["egress.bin", "dlq.bin"] {
        let dir = scratch("unreadable-sink");
        write_sinks(&dir, 1, 1);
        std::fs::remove_file(dir.join(sink)).unwrap();
        assert!(refused(&dir).contains(sink));
    }
    for image in ["sp.a", "sp.b"] {
        let dir = scratch("unreadable-image");
        write_sinks(&dir, 1, 1);
        std::fs::create_dir(dir.join(image)).unwrap();
        assert!(refused(&dir).contains(image));
    }
}

/// Each case leaves out or spoils exactly the files that none of its checks needs.
// @spec NC-GYM-CARD-ENGINE-RUN-085, NC-GYM-CARD-ENGINE-RUN-089, NC-GYM-CARD-ENGINE-RUN-132, NC-GYM-CARD-ENGINE-RUN-142
#[test]
fn files_that_no_check_of_the_run_needs_are_not_read() {
    let spoiled_images = |name: &str| {
        let dir = scratch(name);
        std::fs::create_dir(dir.join("sp.a")).unwrap();
        std::fs::create_dir(dir.join("sp.b")).unwrap();
        dir
    };
    let facts = |dir: &Path, options: &Options, expected: Expected| read_end_facts(dir, options, &expected, 100).unwrap();

    let dir = spoiled_images("unneeded-all");
    facts(&dir, &stop_at(1), NONE);
    facts(&dir, &stop_at(1), Expected { last_epoch: Some(1), ..NONE });

    let dir = spoiled_images("unneeded-dlq");
    std::fs::write(dir.join("egress.bin"), [1; 384]).unwrap();
    assert_eq!(facts(&dir, &stop_at(1), Expected { egress_records: Some(3), ..NONE }).egress_records, 3);

    let dir = spoiled_images("unneeded-egress");
    std::fs::write(dir.join("dlq.bin"), [1; 256]).unwrap();
    assert_eq!(facts(&dir, &stop_at(1), Expected { dead_letters: Some(2), ..NONE }).dead_letters, 2);

    let dir = scratch("unneeded-sinks");
    std::fs::write(dir.join("sp.b"), image_bytes(4, 99)).unwrap();
    assert_eq!(facts(&dir, &Options::default(), NONE).last_commit, Some(99));
}
