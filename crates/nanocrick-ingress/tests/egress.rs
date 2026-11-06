//! Claim-ticket egress (`ingress-design.md` §6).
mod common;
use common::*;
use nc_abi::{status, WireRecord};
use nc_ingress::{Claim, ClaimTicketEgress, CoatTicket};
use std::path::Path;

/// An ALERT record with the ticket of `blob` at `offset`, CRC set.
fn alert(seq: u64, domain: u32, offset: u64, blob: &[u8]) -> WireRecord {
    let mut r = zeroed();
    r.sequence_id = seq;
    r.timestamp_ns = 1_000 + seq;
    r.domain_id = domain;
    r.category_code = 5411;
    r.status_flag = status::ALERT;
    r.layout_id = 1;
    r.primary_value = -12;
    r.secondary_value = u64::MAX;
    r.record_flags = nc_abi::NC_RECFLAG_CRC_PRESENT;
    CoatTicket { slab_offset: offset, slab_len: blob.len() as u32, slab_crc32: crc32fast::hash(blob) }.write(&mut r);
    r.record_crc32 = nc_abi::record_crc32(&r);
    r
}

fn recrc(mut r: WireRecord) -> WireRecord {
    r.record_crc32 = nc_abi::record_crc32(&r);
    r
}

fn enrich(r: &WireRecord) -> String {
    format!(
        "{{\"sequence_id\":{},\"timestamp_ns\":{},\"domain_id\":{},\"category_code\":{},\"primary_value\":{},\"secondary_value\":{}}}",
        r.sequence_id, r.timestamp_ns, r.domain_id, r.category_code, r.primary_value, r.secondary_value
    )
}

/// A slab of `blobs` and an alert per blob.
fn slab_and_alerts(dir: &Path, blobs: &[&[u8]]) -> (std::path::PathBuf, Vec<WireRecord>) {
    let mut slab = Vec::new();
    let mut recs = Vec::new();
    for (i, b) in blobs.iter().enumerate() {
        recs.push(alert(i as u64, i as u32, slab.len() as u64, b));
        slab.extend_from_slice(b);
    }
    (write(dir, "slab.bin", &slab), recs)
}

fn claim_all(slab: &Path, recs: &[WireRecord]) -> Vec<Claim> {
    let mut c = ClaimTicketEgress::open(slab, None).unwrap();
    recs.iter().map(|r| c.claim(r).unwrap()).collect()
}

// @spec NC-INGRESS-EGRESS-004, NC-INGRESS-EGRESS-005
#[test]
fn alert_lines_splice_the_enrichment_before_the_final_brace() {
    let dir = scratch("eg-line");
    let blobs: [&[u8]; 5] = [b"{\"a\":1,\"b\":[1,2]}", b"{\"x\":\"}\"}  \t", b"{}", b"  {  }\r\n", b"{\"k\":{\"nanocrick\":1}}"];
    let (slab, recs) = slab_and_alerts(&dir, &blobs);
    let got = claim_all(&slab, &recs);
    let line = |i: usize| match &got[i] {
        Claim::Alert(l) => String::from_utf8(l.clone()).unwrap(),
        other => panic!("{other:?}"),
    };
    assert_eq!(line(0), format!("{{\"a\":1,\"b\":[1,2],\"nanocrick\":{}}}\n", enrich(&recs[0])));
    assert_eq!(line(1), format!("{{\"x\":\"}}\",\"nanocrick\":{}}}\n", enrich(&recs[1])));
    assert_eq!(line(2), format!("{{\"nanocrick\":{}}}\n", enrich(&recs[2])));
    assert_eq!(line(3), format!("{{\"nanocrick\":{}}}\n", enrich(&recs[3])));
    // A nested `nanocrick` key is not reserved.
    assert_eq!(line(4), format!("{{\"k\":{{\"nanocrick\":1}},\"nanocrick\":{}}}\n", enrich(&recs[4])));
    assert_eq!(enrich(&recs[0]), "{\"sequence_id\":0,\"timestamp_ns\":1000,\"domain_id\":0,\"category_code\":5411,\"primary_value\":-12,\"secondary_value\":18446744073709551615}");
}

// @spec NC-INGRESS-EGRESS-002
#[test]
fn unclaimed_reasons_in_order() {
    let dir = scratch("eg-reasons");
    let blobs: [&[u8]; 4] = [b"{\"a\":1}", b"[1,2]", b"{\"nanocrick\":2}", b"{\"nan\\u006fcrick\":3}"];
    let (slab, good) = slab_and_alerts(&dir, &blobs);
    let slab_len = read(&slab).len() as u64;
    let g = good[0];
    let mut normal = g;
    normal.status_flag = status::NORMAL;
    let normal = recrc(normal);
    let mut badcrc = g;
    badcrc.record_crc32 ^= 1;
    let mut nocrc = g;
    nocrc.record_flags = 0;
    nocrc.record_crc32 = 0xDEAD;
    let mut empty = g;
    CoatTicket { slab_len: 0, ..CoatTicket::read(&g) }.write(&mut empty);
    let mut past = g;
    CoatTicket { slab_offset: slab_len - 3, ..CoatTicket::read(&g) }.write(&mut past);
    let mut overflow = g;
    CoatTicket { slab_offset: u64::MAX - 2, ..CoatTicket::read(&g) }.write(&mut overflow);
    let mut blobcrc = g;
    CoatTicket { slab_crc32: CoatTicket::read(&g).slab_crc32 ^ 1, ..CoatTicket::read(&g) }.write(&mut blobcrc);
    // A record failing several checks gets the first: not an alert, bad CRC, empty ticket.
    let mut several = empty;
    several.status_flag = status::NORMAL;
    several.record_crc32 ^= 7;
    let mut crc_and_empty = empty;
    crc_and_empty.record_crc32 ^= 7;
    let cases = [
        (normal, "not_alert"),
        (badcrc, "record_crc_mismatch"),
        (recrc(empty), "empty_ticket"),
        (recrc(past), "ticket_out_of_range"),
        (recrc(overflow), "ticket_out_of_range"),
        (recrc(blobcrc), "blob_crc_mismatch"),
        (good[1], "blob_not_object"),
        (good[2], "reserved_key"),
        (good[3], "reserved_key"),
        (several, "not_alert"),
        (crc_and_empty, "record_crc_mismatch"),
    ];
    let mut c = ClaimTicketEgress::open(&slab, None).unwrap();
    for (i, (r, want)) in cases.iter().enumerate() {
        assert_eq!(c.claim(r).unwrap(), Claim::Unclaimed(want), "case {i}");
    }
    // Without CRC_PRESENT the CRC field is not checked.
    assert!(matches!(c.claim(&nocrc).unwrap(), Claim::Alert(_)));
    // Arbitrary bytes never panic.
    let mut x = 0x9E37_79B9_7F4A_7C15u64;
    for _ in 0..2000 {
        let mut r = zeroed();
        for b in nc_abi::bytemuck::bytes_of_mut(&mut r) {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            *b = x as u8;
        }
        r.status_flag = status::ALERT;
        let _ = c.claim(&r).unwrap();
    }
}

// @spec NC-INGRESS-EGRESS-003, NC-INGRESS-COAT-005
#[test]
fn one_exact_positional_read_per_ticket() {
    let dir = scratch("eg-read");
    let blobs: [&[u8]; 3] = [b"{\"a\":1}", b"{\"bb\":22}", b"{\"ccc\":333}"];
    let (slab, mut recs) = slab_and_alerts(&dir, &blobs);
    let mut n = recs[1];
    n.status_flag = status::NORMAL;
    recs.push(recrc(n));
    let rec = Rec::default();
    let mut c = ClaimTicketEgress::open_with_storage(&slab, None, rec.clone()).unwrap();
    rec.take();
    for r in &recs {
        c.claim(r).unwrap();
    }
    let log = rec.take();
    assert_eq!(log, vec!["read_at slab.bin 0 7", "read_at slab.bin 7 9", "read_at slab.bin 16 11"]);
}

fn egress_file(dir: &Path, recs: &[WireRecord]) -> std::path::PathBuf {
    write(dir, "egress.bin", bytes_of(recs))
}

// @spec NC-INGRESS-EGRESS-001, NC-INGRESS-EGRESS-006
#[test]
fn one_line_per_record_in_egress_order() {
    let dir = scratch("eg-process");
    let blobs: [&[u8]; 3] = [b"{\"a\":1}", b"[]", b"{\"c\":3}"];
    let (slab, mut recs) = slab_and_alerts(&dir, &blobs);
    let mut n = recs[0];
    n.status_flag = status::NORMAL;
    n.sequence_id = 99;
    n.domain_id = 7;
    recs.insert(1, recrc(n));
    let eg = egress_file(&dir, &recs);
    let mut c = ClaimTicketEgress::open(&slab, None).unwrap();
    let (mut alerts, mut unclaimed) = (Vec::new(), Vec::new());
    let st = c.process(&eg, &mut alerts, Some(&mut unclaimed)).unwrap();
    assert_eq!((st.records_in, st.alerts_out, st.unclaimed), (4, 2, 2));
    let a = String::from_utf8(alerts).unwrap();
    assert_eq!(a.lines().count(), 2);
    assert!(a.starts_with("{\"a\":1,\"nanocrick\":{\"sequence_id\":0,"));
    assert!(a.lines().nth(1).unwrap().starts_with("{\"c\":3,\"nanocrick\":{\"sequence_id\":2,"));
    assert_eq!(String::from_utf8(unclaimed).unwrap(), "{\"egress_index\":1,\"reason\":\"not_alert\",\"sequence_id\":99,\"domain_id\":7}\n{\"egress_index\":2,\"reason\":\"blob_not_object\",\"sequence_id\":1,\"domain_id\":1}\n");
    // Without an unclaimed output the records are counted only.
    let mut alerts = Vec::new();
    let st = c.process(&eg, &mut alerts, None).unwrap();
    assert_eq!(st.unclaimed, 2);
    // An empty egress file writes nothing.
    let empty = write(&dir, "empty.bin", b"");
    let mut alerts = Vec::new();
    assert_eq!(c.process(&empty, &mut alerts, None).unwrap().records_in, 0);
    assert!(alerts.is_empty());
}

// @spec NC-INGRESS-EGRESS-010
#[test]
fn a_truncated_egress_file_is_input_truncated() {
    let dir = scratch("eg-trunc");
    let (slab, recs) = slab_and_alerts(&dir, &[b"{}"]);
    let mut b = bytes_of(&recs);
    b.pop();
    let eg = write(&dir, "egress.bin", b);
    let mut c = ClaimTicketEgress::open(&slab, None).unwrap();
    let mut alerts = Vec::new();
    let e = c.process(&eg, &mut alerts, None).unwrap_err();
    assert_eq!((e.code, e.exit_code), ("NC-E-INPUT-TRUNCATED", 65));
    assert!(alerts.is_empty());
}
