// lane: run-start
use super::*;
use crate::world::{ActivityClass, Behaviour, Category, Derivation, LimitBand, PayerClass, PaymentParams, RecordCounts, Rules, WorldCounts, WorldParams};
use nanocrick::abi::status;
use sha2::{Digest, Sha256};
use std::io::{Cursor, SeekFrom};

/// The manifest of two accounts with four approvals each over one month, for these stream bytes.
fn manifest(stream: &[u8]) -> Manifest {
    Manifest {
        generator_version: 1,
        params: WorldParams {
            rules: Rules::V1,
            seed: 7,
            accounts: 2,
            start_date: 21_184,
            end_date: 21_214,
            settlement_period_s: 3_600,
            approvals_per_account: 4,
            issuers: 4,
            merchants: 500,
            limit_bands: vec![LimitBand { weight: 1, low: 50_000, high: 150_000 }],
            limit_step: 10_000,
            cycle_day_min: 1,
            cycle_day_max: 28,
            activity_classes: vec![ActivityClass { weight: 1, rate: 300 }],
            candidates_per_day: 24,
            hour_weights: vec![1; 24],
            burst_permille: 5,
            burst_size_min: 2,
            burst_size_max: 20,
            burst_gap_max_s: 90,
            categories: vec![Category { code: 5_411, weight: 1, low: 500, high: 20_000 }],
            submission_step_s: 900,
            clearing_lag_weights: vec![1],
            prompt_permille: 20,
            prompt_max_s: 600,
        },
        statements_per_account: 1,
        slot_count: 15,
        records: RecordCounts::default(),
        world: WorldCounts::default(),
        ingress_bytes: stream.len() as u64,
        ingress_sha256: Sha256::digest(stream).into(),
        derivation: Derivation::None,
    }
}

/// Records that hold nothing but their `status_flag`.
fn stream(flags: &[u8]) -> Vec<u8> {
    let mut bytes = vec![0u8; flags.len() * 128];
    for (i, flag) in flags.iter().enumerate() {
        bytes[i * 128 + 22] = *flag;
    }
    bytes
}

const GOOD: [u8; 4] = [status::NORMAL, status::TICK, status::CHECKPOINT, status::END_OF_STREAM];

fn refused(bytes: &[u8], manifest: &Manifest, code: &str) -> String {
    let e = check_stream(&mut Cursor::new(bytes), manifest).unwrap_err();
    assert_eq!((e.code, e.exit_code), (code, 65), "{e}");
    e.detail
}

// @spec NC-GYM-CARD-ENGINE-RUN-137
#[test]
fn a_stream_that_its_manifest_describes_and_that_ends_in_checkpoint_and_end_of_stream_passes() {
    for flags in [&GOOD[..], &GOOD[2..]] {
        let bytes = stream(flags);
        check_stream(&mut Cursor::new(&bytes), &manifest(&bytes)).unwrap();
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-137
#[test]
fn a_stream_longer_than_any_read_buffer_is_hashed_whole() {
    let mut flags = vec![status::NORMAL; 40_000];
    flags.extend(&GOOD[2..]);
    let mut bytes = stream(&flags);
    let m = manifest(&bytes);
    check_stream(&mut Cursor::new(&bytes), &m).unwrap();
    bytes[39_999 * 128] ^= 1;
    refused(&bytes, &m, "CARD-E-INGRESS-MISMATCH");
}

// @spec NC-GYM-CARD-ENGINE-RUN-039
#[test]
fn a_stream_of_another_length_than_the_manifest_says_is_a_mismatch() {
    let bytes = stream(&GOOD);
    for other in [&bytes[..384], &bytes[..511], &[bytes.as_slice(), &[0]].concat()[..], &[][..]] {
        refused(other, &manifest(&bytes), "CARD-E-INGRESS-MISMATCH");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-040
#[test]
fn a_stream_of_the_right_length_with_one_changed_bit_is_a_mismatch_wherever_the_bit_is() {
    let bytes = stream(&GOOD);
    for at in [0, 200, 511] {
        let mut changed = bytes.clone();
        changed[at] ^= 0x80;
        refused(&changed, &manifest(&bytes), "CARD-E-INGRESS-MISMATCH");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-041
#[test]
fn a_stream_that_is_no_whole_number_of_records_is_refused_for_its_end() {
    for extra in [1, 22, 127] {
        let mut bytes = stream(&GOOD);
        bytes.extend(vec![0; extra]);
        refused(&bytes, &manifest(&bytes), "CARD-E-STREAM-END");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-107
#[test]
fn a_stream_of_no_record_or_one_is_refused_for_its_end() {
    for flags in [&[][..], &[status::END_OF_STREAM], &[status::CHECKPOINT]] {
        let bytes = stream(flags);
        refused(&bytes, &manifest(&bytes), "CARD-E-STREAM-END");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-042
#[test]
fn any_other_pair_of_last_records_is_refused() {
    use status::{CHECKPOINT, END_OF_STREAM, NORMAL, TICK};
    for pair in [[NORMAL, END_OF_STREAM], [TICK, END_OF_STREAM], [CHECKPOINT, NORMAL], [CHECKPOINT, CHECKPOINT], [END_OF_STREAM, CHECKPOINT], [END_OF_STREAM, END_OF_STREAM]] {
        let bytes = stream(&[&GOOD[..], &pair].concat());
        refused(&bytes, &manifest(&bytes), "CARD-E-STREAM-END");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-043
#[test]
fn a_last_checkpoint_the_host_would_reject_passes_the_check_of_the_streams_end() {
    let mut bytes = stream(&GOOD);
    bytes[2 * 128 + 24] = 1; // a control record with a primary value is malformed
    check_stream(&mut Cursor::new(&bytes), &manifest(&bytes)).unwrap();
}

/// The length and the hash share a code name, so their order shows in the message.
// @spec NC-GYM-CARD-ENGINE-RUN-045
#[test]
fn a_wrong_length_is_reported_before_the_hash_that_differs_with_it() {
    let bytes = stream(&GOOD);
    let detail = refused(&bytes[..256], &manifest(&bytes), "CARD-E-INGRESS-MISMATCH");
    assert!(detail.contains("512") && detail.contains("256"), "names both lengths: {detail}");
    assert!(!detail.contains("SHA-256"), "{detail}");
    let mut changed = bytes.clone();
    changed[0] ^= 1;
    assert!(refused(&changed, &manifest(&bytes), "CARD-E-INGRESS-MISMATCH").contains("SHA-256"));
}

// @spec NC-GYM-CARD-ENGINE-RUN-045
#[test]
fn a_wrong_hash_is_reported_before_a_bad_end_of_the_stream() {
    let bytes = stream(&GOOD[..2]);
    let mut changed = bytes.clone();
    changed[0] ^= 1;
    refused(&changed, &manifest(&bytes), "CARD-E-INGRESS-MISMATCH");
}

/// A stream whose reads or seeks fail.
struct Broken {
    seeks: bool,
}

impl Read for Broken {
    fn read(&mut self, _buf: &mut [u8]) -> std::io::Result<usize> {
        Err(std::io::Error::other("the disk is gone"))
    }
}

impl Seek for Broken {
    fn seek(&mut self, _to: SeekFrom) -> std::io::Result<u64> {
        if self.seeks {
            Ok(512)
        } else {
            Err(std::io::Error::other("the disk is gone"))
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-044
#[test]
fn a_stream_that_cannot_be_read_is_an_io_error() {
    let m = manifest(&stream(&GOOD));
    for seeks in [true, false] {
        let e = check_stream(&mut Broken { seeks }, &m).unwrap_err();
        assert_eq!((e.code, e.exit_code), ("NC-E-IO", 74), "{e}");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-036
#[test]
fn a_manifest_of_another_rules_version_is_refused() {
    // The rules know version 5, and no manifest can state its parameters.
    for rules_version in [0, 5, 6] {
        let mut m = manifest(&[]);
        m.params.rules = Rules::of(rules_version);
        let e = check_lines(&m, 1, 15).unwrap_err();
        assert_eq!((e.code, e.exit_code), ("CARD-E-MANIFEST", 65), "{e}");
        assert!(e.detail.contains(&format!("rules_version is {rules_version}, this program follows 1 to 4")), "{e}");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-036, NC-GYM-CARD-ENGINE-RUN-144
#[test]
fn a_manifest_of_a_rules_version_from_1_to_4_passes_the_check_of_its_lines() {
    let payments = PaymentParams {
        payer_classes: vec![PayerClass { behaviour: Behaviour::Full, weight: 1 }],
        payment_lead_weights: vec![1],
        payment_late_max_days: 10,
        payment_stop_max: 6,
        payment_over_max: 20_000,
        payment_split_permille: 100,
        payment_edge_permille: 100,
    };
    for rules in [Rules::V1, Rules::V2(payments), Rules::of(3), Rules::of(4)] {
        let mut m = manifest(&[]);
        m.params.rules = rules;
        check_lines(&m, 1, 15).unwrap();
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-038
#[test]
fn a_manifest_whose_derived_lines_differ_from_the_derived_values_is_refused_and_an_equal_one_is_not() {
    let m = manifest(&[]);
    check_lines(&m, 1, 15).unwrap();
    for (statements, slot_count, line) in [(2, 15, "statements_per_account"), (1, 17, "slot_count")] {
        let e = check_lines(&m, statements, slot_count).unwrap_err();
        assert_eq!((e.code, e.exit_code), ("CARD-E-MANIFEST", 65), "{e}");
        assert!(e.detail.contains(line), "{e}");
    }
}

/// Another generator's stream is as good as this one's: only the rules decide what a run does.
// @spec NC-GYM-CARD-ENGINE-RUN-036
#[test]
fn the_generator_version_is_not_judged() {
    check_lines(&Manifest { generator_version: 99, ..manifest(&[]) }, 1, 15).unwrap();
}

// @spec NC-GYM-CARD-ENGINE-RUN-210, NC-GYM-CARD-ENGINE-RUN-225, NC-GYM-CARD-ENGINE-RUN-029
#[test]
fn a_partition_fits_a_rules_version_when_it_splits_the_operators_of_its_chain() {
    let three: [&[usize]; 4] = [&[3], &[2, 1], &[1, 2], &[1, 1, 1]];
    let four: [&[usize]; 8] = [&[4], &[3, 1], &[2, 2], &[1, 3], &[2, 1, 1], &[1, 2, 1], &[1, 1, 2], &[1, 1, 1, 1]];
    let neither: [&[usize]; 6] = [&[], &[5], &[2, 0, 2], &[0, 3], &[1, 1, 1, 1, 1], &[usize::MAX, 5]];
    let options = |partition: &[usize]| {
        let mut o = Options::default();
        o.topology.partition = Some(partition.to_vec());
        o
    };
    for version in 1..=5 {
        Options::default().fits(version).unwrap();
        let (good, bad) = if version == 5 { (&four[..], &three[..]) } else { (&three[..], &four[..]) };
        for partition in good {
            options(partition).fits(version).unwrap();
        }
        for partition in bad.iter().chain(&neither) {
            let e = options(partition).fits(version).unwrap_err();
            assert_eq!((e.code, e.exit_code), ("NC-E-USAGE", 64), "version {version}, {partition:?}");
            assert!(e.detail.contains("partition") && e.detail.contains(&format!("rules version {version}")), "{e}");
        }
    }
}
