mod common;
use common::*;
use nc_core::nc_abi::{bytemuck, dlq, WireRecord, NC_DLQ_OP_HOST};

const PARTITIONS: [&str; 3] = ["3", "2,1", "1,1,1"];

fn fixtures() -> [(&'static str, Vec<WireRecord>); 3] {
    [("g1", nc_datagen::g1()), ("g2", nc_datagen::g2()), ("g3", nc_datagen::g3())]
}

// @spec NC-CORE-RT-040, NC-CORE-RT-041
#[test]
fn g1_run_reports_the_json_stop_line() {
    let d = RunDir::new("g1-json", &nc_datagen::g1());
    let o = d.run("3", &[]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let line = stop_line(&o);
    let f = |k| json_field(&line, k).unwrap_or_else(|| panic!("missing {k} in {line}"));
    assert_eq!(f("code"), "NC-OK");
    assert_eq!(f("stop"), "end_of_stream");
    assert_eq!(f("records_in"), "10001");
    assert_eq!(f("records_control"), "5");
    assert_eq!((f("epochs_committed"), f("last_epoch")), ("4".into(), "4".into()));
    let n = |k| f(k).parse::<u64>().unwrap();
    assert_eq!(n("records_out") + n("records_dlq") + n("records_dropped") + n("records_control"), n("records_in"));
    assert!(n("records_out") > 0, "the reference chain emits alerts on G1");
}

// @spec NC-DST-CONF-021
#[test]
fn milestone_g1_is_byte_identical_across_partitions() {
    let base = RunDir::new("g1-p3", &nc_datagen::g1());
    assert!(base.run("3", &[]).status.success());
    let want = base.artifacts();
    for p in ["2,1", "1,1,1"] {
        let d = RunDir::new("g1-split", &nc_datagen::g1());
        let o = d.run(p, &[]);
        assert!(o.status.success(), "partition {p}: {}", String::from_utf8_lossy(&o.stderr));
        let got = d.artifacts();
        assert!(got.0 == want.0, "egress differs for partition {p}");
        assert!(got.1 == want.1, "DLQ differs for partition {p}");
        assert!(got.2 == want.2, "export differs for partition {p}");
    }
}

// @spec NC-DST-CONF-021
#[test]
fn native_matrix_is_byte_identical_for_g1_g2_g3() {
    for (name, recs) in fixtures() {
        let base = RunDir::new(name, &recs);
        assert!(base.run("3", &[]).status.success());
        let want = base.artifacts();
        for p in PARTITIONS {
            for batch in ["1", "7", "4096"] {
                for ring in ["2", "1024"] {
                    for verify in [false, true] {
                        let mut extra = vec!["--batch", batch, "--ring", ring];
                        if verify {
                            extra.push("--verify-ownership");
                        }
                        let d = RunDir::new(name, &recs);
                        let o = d.run(p, &extra);
                        assert!(o.status.success(), "{name} {p} {extra:?}: {}", String::from_utf8_lossy(&o.stderr));
                        assert!(d.artifacts() == want, "{name} partition {p} {extra:?} differs from the baseline");
                    }
                }
            }
        }
    }
}

// @spec NC-DST-CONF-020
#[test]
fn g3_dead_letters_every_bad_record_with_its_reason() {
    let g3 = nc_datagen::g3();
    let d = RunDir::new("g3-dlq", &g3);
    assert!(d.run("3", &[]).status.success());
    let bytes = std::fs::read(d.p("dlq.bin")).unwrap();
    let got: Vec<(u64, u8, u16)> = bytes
        .chunks(128)
        .map(|c| bytemuck::pod_read_unaligned::<WireRecord>(c))
        .map(|r| (r.sequence_id, r.dlq_op_index, r.dlq_reason))
        .collect();
    let mut want: Vec<(usize, u8, u16)> = vec![
        (100, NC_DLQ_OP_HOST, dlq::UNKNOWN_STATUS),
        (200, NC_DLQ_OP_HOST, dlq::UNKNOWN_STATUS),
        (300, NC_DLQ_OP_HOST, dlq::UNEXPECTED_STATUS),
        (400, NC_DLQ_OP_HOST, dlq::CRC_MISMATCH),
        (501, NC_DLQ_OP_HOST, dlq::CRC_MISMATCH),
        (2600, NC_DLQ_OP_HOST, dlq::RESERVED_NONZERO),
        (2700, NC_DLQ_OP_HOST, dlq::RESERVED_NONZERO),
        (2800, NC_DLQ_OP_HOST, dlq::RESERVED_NONZERO),
        (2900, NC_DLQ_OP_HOST, dlq::RESERVED_NONZERO),
        (3000, NC_DLQ_OP_HOST, dlq::POISON_MARKED),
        (5100, NC_DLQ_OP_HOST, dlq::UNKNOWN_LAYOUT),
        (5200, NC_DLQ_OP_HOST, dlq::LAYOUT_MISMATCH),
        (5300, NC_DLQ_OP_HOST, dlq::DOMAIN_OUT_OF_RANGE),
        (5400, NC_DLQ_OP_HOST, dlq::DOMAIN_OUT_OF_RANGE),
        (5500, NC_DLQ_OP_HOST, dlq::BARRIER_REGRESSION),
        (7600, NC_DLQ_OP_HOST, dlq::MALFORMED_CONTROL),
        (7700, NC_DLQ_OP_HOST, dlq::MALFORMED_CONTROL),
        (7800, 0, dlq::OPERATOR_REJECT),
        (7900, NC_DLQ_OP_HOST, dlq::RESERVED_NONZERO),
    ];
    for i in (0..10_000).filter(|i| (i + 1) % 997 == 0) {
        want.push((i, NC_DLQ_OP_HOST, dlq::POISON_MARKED));
    }
    want.sort();
    let want: Vec<(u64, u8, u16)> = want.into_iter().map(|(i, op, r)| (g3[i].sequence_id, op, r)).collect();
    assert_eq!(got, want);
}
