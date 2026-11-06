//! JSONL adapter: units, mapping evaluation, record form, rejects, hashing, interning, coat
//! check and barriers (`ingress-design.md` §2–§5).
mod common;
use common::*;
use nc_abi::{status, WireRecord};
use nc_core::pipeline::Source;
use nc_ingress::{CoatTicket, IngressConfig, JsonlInput, JsonlSource, Mapping};
use std::path::{Path, PathBuf};

struct Run {
    dir: PathBuf,
    recs: Vec<WireRecord>,
    src: JsonlSource,
}

impl Run {
    fn slab(&self) -> Vec<u8> {
        read(&self.dir.join("slab.bin"))
    }
    fn interner(&self) -> Vec<u8> {
        read(&self.dir.join("interner.bin"))
    }
    fn rejects(&self) -> String {
        read_str(&self.dir.join("rejects.jsonl"))
    }
    fn data(&self) -> Vec<WireRecord> {
        data(&self.recs)
    }
}

fn cfg_for(dir: &Path, m: &Mapping) -> IngressConfig {
    IngressConfig {
        slab: m.coat_check().then(|| dir.join("slab.bin")),
        interner: m.interns().then(|| dir.join("interner.bin")),
        rejects: Some(dir.join("rejects.jsonl")),
        barrier_every: None,
        barrier_bytes: None,
    }
}

/// Opens, `seek(0)`, `restore_sidecar(0)` (through the `Source` trait) and drains.
fn run_with(name: &str, mapping: &str, input: &[u8], tweak: impl FnOnce(&mut IngressConfig), batch: usize) -> Run {
    let dir = scratch(name);
    let m = Mapping::from_yaml(mapping).unwrap();
    let mut cfg = cfg_for(&dir, &m);
    tweak(&mut cfg);
    let p = write(&dir, "in.jsonl", input);
    let mut src = JsonlSource::open(m, JsonlInput::File(p), cfg).unwrap();
    Source::seek(&mut src, 0).unwrap();
    Source::restore_sidecar(&mut src, 0).unwrap();
    let recs = drain(&mut src, batch);
    Run { dir, recs, src }
}

fn run(name: &str, mapping: &str, input: &[u8]) -> Run {
    run_with(name, mapping, input, |_| {}, 64)
}

const COAT: &str = "layout: 1\ncoat_check: true\nfields:\n  category_code: { from: c }\n";
const PLAIN: &str = "layout: 1\nfields:\n  category_code: { from: c }\n";

// @spec NC-INGRESS-SRC-001
#[test]
fn units_are_lines_with_terminators_and_bom_removed() {
    let input = b"\xEF\xBB\xBF{\"c\":1}\r\n{\"c\":2}\n{\"c\":3}\r{\"c\":4}\n{\"c\":5}";
    let r = run("units", COAT, input);
    let d = r.data();
    assert_eq!(d.iter().map(|x| x.category_code).collect::<Vec<_>>(), vec![1, 2, 5]);
    // The third line keeps its lone CR, so it is one unit that is not valid JSON.
    assert_eq!(r.rejects(), "{\"source_index\":2,\"reason\":\"invalid_json\",\"target\":null}\n");
    assert_eq!(r.slab(), b"{\"c\":1}{\"c\":2}{\"c\":5}");
    // A file ending in a terminator has no extra unit.
    let r = run("units2", COAT, b"{\"c\":1}\n{\"c\":2}\n");
    assert_eq!(r.data().len(), 2);
    assert_eq!(r.src.stats().units_in, 2);
    // A byte-order mark is removed from the first unit only.
    let r = run("units3", COAT, b"{\"c\":1}\n\xEF\xBB\xBF{\"c\":2}\n");
    assert_eq!(r.data().len(), 1);
    assert_eq!(r.rejects(), "{\"source_index\":1,\"reason\":\"invalid_json\",\"target\":null}\n");
}

// @spec NC-INGRESS-SRC-002
#[test]
fn blank_units_yield_nothing_but_occupy_their_index() {
    let r = run("blank", PLAIN, b"\n   \n\t\r\n{\"c\":1}\n \r \n[1]\n");
    assert_eq!(r.data().len(), 1);
    assert_eq!(r.src.stats().units_in, 2);
    assert_eq!(r.rejects(), "{\"source_index\":5,\"reason\":\"not_an_object\",\"target\":null}\n");
    // A non-breaking space is not whitespace.
    let r = run("blank2", PLAIN, "\u{a0}\n".as_bytes());
    assert_eq!(r.rejects(), "{\"source_index\":0,\"reason\":\"invalid_json\",\"target\":null}\n");
}

// @spec NC-INGRESS-SRC-003
#[test]
fn invalid_json_and_invalid_utf8_are_invalid_json() {
    let r = run("invalid", PLAIN, b"{\"c\":1\n{\"c\":\"\xff\"}\n{\"c\":1} x\n{c:1}\n{\"c\":\"\\ud800\"}\n{\"c\":1}\n");
    let lines: Vec<&str> = r.rejects().lines().map(|_| "").collect();
    assert_eq!(lines.len(), 5);
    for (i, l) in r.rejects().lines().enumerate() {
        assert_eq!(l, format!("{{\"source_index\":{i},\"reason\":\"invalid_json\",\"target\":null}}"));
    }
    assert_eq!(r.data().len(), 1);
}

// @spec NC-INGRESS-SRC-004
#[test]
fn json_that_is_not_an_object_is_not_an_object() {
    let r = run("notobj", PLAIN, b"[1]\n\"x\"\n3\nnull\ntrue\n  {\"c\":1}  \n");
    let reasons: Vec<String> = r.rejects().lines().map(String::from).collect();
    assert_eq!(reasons.len(), 5);
    assert!(reasons.iter().all(|l| l.contains("\"not_an_object\"")));
    assert_eq!(r.data().len(), 1);
}

// @spec NC-INGRESS-MAP-002
#[test]
fn paths_walk_objects_and_reject_missing_fields() {
    let m = "layout: 1\nfields:\n  category_code: { from: a.b.c }\n";
    let r = run("paths", m, b"{\"a\":{\"b\":{\"c\":7}}}\n{\"a\":{\"b\":{}}}\n{\"a\":{\"b\":5}}\n{\"a\":[{\"b\":{\"c\":1}}]}\n{\"a\":{\"b\":{\"c\":null}}}\n{\"x\":1}\n{\"a\":null}\n");
    assert_eq!(r.data().iter().map(|x| x.category_code).collect::<Vec<_>>(), vec![7]);
    for (i, l) in r.rejects().lines().enumerate() {
        assert_eq!(l, format!("{{\"source_index\":{},\"reason\":\"missing_field\",\"target\":\"category_code\"}}", i + 1));
    }
    assert_eq!(r.rejects().lines().count(), 6);
}

// @spec NC-INGRESS-MAP-003, NC-INGRESS-MAP-004, NC-INGRESS-MAP-005, NC-INGRESS-MAP-014
#[test]
fn integer_coercion_classifies_raw_number_text() {
    let m = "layout: 1\nfields:\n  secondary_value: { from: v }\n  category_code: { from: c }\n";
    let input = b"{\"v\":18446744073709551615,\"c\":\"65535\"}\n{\"v\":18446744073709551616,\"c\":1}\n{\"v\":1.0,\"c\":1}\n{\"v\":1e3,\"c\":1}\n{\"v\":1,\"c\":-1}\n{\"v\":1,\"c\":\"70000\"}\n{\"v\":\"12a\",\"c\":1}\n{\"v\":true,\"c\":1}\n{\"v\":100000000000000000000000000000000000000000,\"c\":1}\n";
    let r = run("ints", m, input);
    let d = r.data();
    assert_eq!(d.len(), 1);
    assert_eq!((d[0].secondary_value, d[0].category_code), (u64::MAX, 65535));
    let got: Vec<String> = r.rejects().lines().map(String::from).collect();
    let want = [
        (1, "out_of_range", "secondary_value"),
        (2, "not_an_integer", "secondary_value"),
        (3, "not_an_integer", "secondary_value"),
        (4, "out_of_range", "category_code"),
        (5, "out_of_range", "category_code"),
        (6, "not_an_integer", "secondary_value"),
        (7, "not_an_integer", "secondary_value"),
        (8, "out_of_range", "secondary_value"),
    ];
    assert_eq!(got.len(), want.len());
    for (l, (i, why, t)) in got.iter().zip(want) {
        assert_eq!(l, &format!("{{\"source_index\":{i},\"reason\":\"{why}\",\"target\":\"{t}\"}}"));
    }
}

// @spec NC-INGRESS-MAP-006, NC-INGRESS-MAP-007, NC-INGRESS-MAP-008, NC-INGRESS-MAP-009
#[test]
fn timestamps_through_the_adapter() {
    let rfc = "layout: 1\nfields:\n  timestamp_ns: { from: t, timestamp: rfc3339 }\n";
    let r = run("ts", rfc, b"{\"t\":\"2026-11-06T09:15:02.250Z\"}\n{\"t\":1793956502}\n{\"t\":\"2026-02-30T00:00:00Z\"}\n{\"t\":\"1969-12-31T23:59:59Z\"}\n");
    assert_eq!(r.data()[0].timestamp_ns, 1_793_956_502_250_000_000);
    let got: Vec<String> = r.rejects().lines().map(String::from).collect();
    assert_eq!(got, vec![
        "{\"source_index\":1,\"reason\":\"bad_timestamp\",\"target\":\"timestamp_ns\"}",
        "{\"source_index\":2,\"reason\":\"bad_timestamp\",\"target\":\"timestamp_ns\"}",
        "{\"source_index\":3,\"reason\":\"out_of_range\",\"target\":\"timestamp_ns\"}",
    ]);
    let ms = "layout: 1\nfields:\n  timestamp_ns: { from: t, timestamp: epoch_ms }\n";
    let r = run("tsms", ms, b"{\"t\":1793956502250}\n{\"t\":\"5\"}\n{\"t\":18446744073710}\n");
    assert_eq!(r.data().iter().map(|x| x.timestamp_ns).collect::<Vec<_>>(), vec![1_793_956_502_250_000_000, 5_000_000]);
    assert_eq!(r.rejects(), "{\"source_index\":2,\"reason\":\"out_of_range\",\"target\":\"timestamp_ns\"}\n");
    let s = "layout: 1\nfields:\n  timestamp_ns: { from: t, timestamp: epoch_s }\n";
    assert_eq!(run("tss", s, b"{\"t\":2}\n").data()[0].timestamp_ns, 2_000_000_000);
    let ns = "layout: 1\nfields:\n  timestamp_ns: { from: t, timestamp: epoch_ns }\n";
    assert_eq!(run("tsns", ns, b"{\"t\":2}\n").data()[0].timestamp_ns, 2);
}

// @spec NC-INGRESS-MAP-010
#[test]
fn sequence_auto_counts_data_records_from_the_source_start() {
    let auto = "layout: 1\nfields:\n  sequence_id: { sequence: auto }\n  category_code: { from: c }\n";
    let input = b"{\"c\":1}\n{\"c\":-1}\n\n{\"c\":2}\n{\"c\":3}\n{\"c\":4}\n";
    for m in [auto, PLAIN] {
        let r = run_with("seq", m, input, |c| c.barrier_every = Some(2), 64);
        assert_eq!(r.data().iter().map(|x| x.sequence_id).collect::<Vec<_>>(), vec![0, 1, 2, 3]);
    }
    // A mapped sequence_id takes the field.
    let mapped = "layout: 1\nfields:\n  sequence_id: { from: s, as: u64 }\n";
    assert_eq!(run("seq2", mapped, b"{\"s\":41}\n").data()[0].sequence_id, 41);
}

// @spec NC-INGRESS-MAP-011
#[test]
fn the_first_failure_in_evaluation_order_decides() {
    let m = "layout: 1\nfields:\n  secondary_value: { from: s }\n  primary_value: { from: p }\n  category_code: { from: c }\n  domain_id: { from: d }\n  timestamp_ns: { from: t, timestamp: rfc3339 }\n  sequence_id: { from: q }\npayload:\n  - { offset: 0, width: 1, from: x }\n  - { offset: 1, width: 1, from: y }\n";
    let full = |skip: &[&str]| -> String {
        let all = [("q", "1"), ("t", "\"1970-01-01T00:00:00Z\""), ("d", "1"), ("c", "1"), ("p", "1"), ("s", "1"), ("x", "1"), ("y", "1")];
        let body: Vec<String> = all.iter().filter(|(k, _)| !skip.contains(k)).map(|(k, v)| format!("\"{k}\":{v}")).collect();
        format!("{{{}}}\n", body.join(","))
    };
    let mut input = String::new();
    // Every key missing in turn, together with every later one.
    let keys = ["q", "t", "d", "c", "p", "s", "x", "y"];
    for i in 0..keys.len() {
        input.push_str(&full(&keys[i..]));
    }
    input.push_str(&full(&[]));
    let r = run("order", m, input.as_bytes());
    let targets: Vec<String> = r.rejects().lines().map(|l| l.split("\"target\":").nth(1).unwrap().trim_end_matches('}').to_string()).collect();
    assert_eq!(targets, ["\"sequence_id\"", "\"timestamp_ns\"", "\"domain_id\"", "\"category_code\"", "\"primary_value\"", "\"secondary_value\"", "\"payload[0]\"", "\"payload[1]\""]);
    assert_eq!(r.data().len(), 1);
    // The unit check comes before any target.
    let r = run("order2", m, b"[]\n");
    assert_eq!(r.rejects(), "{\"source_index\":0,\"reason\":\"not_an_object\",\"target\":null}\n");
}

// @spec NC-INGRESS-MAP-012
#[test]
fn a_rejected_unit_consumes_nothing() {
    let m = "layout: 1\nslot_count: 100\ncoat_check: true\nfields:\n  sequence_id: { sequence: auto }\n  domain_id: { from: a, intern: dense }\n  category_code: { from: c }\n";
    // Line 1 would intern "y" (a new input) but fails at category_code.
    let r = run("noeffect", m, b"{\"a\":\"x\",\"c\":1}\n{\"a\":\"y\",\"c\":-5}\n{\"a\":\"z\",\"c\":2}\n");
    let d = r.data();
    assert_eq!(d.iter().map(|x| (x.sequence_id, x.domain_id)).collect::<Vec<_>>(), vec![(0, 0), (1, 1)]);
    assert_eq!(r.slab(), b"{\"a\":\"x\",\"c\":1}{\"a\":\"z\",\"c\":2}");
    assert_eq!(CoatTicket::read(&d[1]).slab_offset, 15);
    assert_eq!(r.src.stats().interned, 2);
    // The interner file holds "x" then "z".
    let i = r.interner();
    assert_eq!(&i[16..17], b"x");
    assert_eq!(&i[21 + 16..21 + 17], b"z");
}

// @spec NC-INGRESS-MAP-013
#[test]
fn a_repeated_key_takes_its_last_occurrence() {
    let m = "layout: 1\nfields:\n  category_code: { from: a.b }\n";
    let r = run("dup", m, b"{\"a\":{\"b\":1},\"a\":{\"b\":2,\"b\":3}}\n{\"a\":{\"b\":1},\"a\":5}\n");
    assert_eq!(r.data().iter().map(|x| x.category_code).collect::<Vec<_>>(), vec![3]);
    assert_eq!(r.rejects(), "{\"source_index\":1,\"reason\":\"missing_field\",\"target\":\"category_code\"}\n");
}

// @spec NC-INGRESS-REC-001, NC-INGRESS-REC-002, NC-INGRESS-REC-003
#[test]
fn record_form() {
    let m = "layout: 0x81\ncoat_check: true\nfields:\n  timestamp_ns: { from: t, timestamp: epoch_ns }\n  domain_id: { from: d }\n  category_code: { from: c }\n  primary_value: { from: p }\n  secondary_value: { from: s }\npayload:\n  - { offset: 16, width: 1, from: a, as: i8 }\n  - { offset: 17, width: 2, from: b, as: u16 }\n  - { offset: 20, width: 4, from: e, as: i32 }\n  - { offset: 24, width: 8, from: f, as: u64 }\n  - { offset: 32, width: 8, from: g, hash: xxh64 }\n";
    let line = b"{\"t\":9,\"d\":7,\"c\":513,\"p\":-2,\"s\":3,\"a\":-1,\"b\":258,\"e\":-2,\"f\":72623859790382856,\"g\":\"k\"}";
    let mut input = line.to_vec();
    input.push(b'\n');
    let r = run("recform", m, &input);
    let d = r.data();
    let x = d[0];
    assert_eq!((x.sequence_id, x.timestamp_ns, x.domain_id, x.category_code, x.primary_value, x.secondary_value), (0, 9, 7, 513, -2, 3));
    assert_eq!((x.status_flag, x.layout_id, x.record_flags, x.dlq_op_index, x.dlq_reason), (0x01, 0x81, 0x01, 0, 0));
    assert_eq!(x.op_scratch, [0; 16]);
    let mut want = [0u8; 64];
    want[0..8].copy_from_slice(&0u64.to_le_bytes());
    want[8..12].copy_from_slice(&(line.len() as u32).to_le_bytes());
    want[12..16].copy_from_slice(&crc32fast::hash(line).to_le_bytes());
    want[16] = 0xFF;
    want[17..19].copy_from_slice(&258u16.to_le_bytes());
    want[20..24].copy_from_slice(&(-2i32).to_le_bytes());
    want[24..32].copy_from_slice(&72623859790382856u64.to_le_bytes());
    want[32..40].copy_from_slice(&xxhash_rust::xxh64::xxh64(b"k", 0).to_le_bytes());
    assert_eq!(x.payload, want);
    assert_eq!(x.record_crc32, nc_abi::record_crc32(&x));
    assert!(nc_core::validate::crc_ok(&x));
    // Unmapped targets are zero.
    let r = run("recform2", "layout: lob_order\n", b"{}\n");
    let x = r.data()[0];
    assert_eq!((x.timestamp_ns, x.domain_id, x.category_code, x.primary_value, x.secondary_value, x.layout_id), (0, 0, 0, 0, 0, 2));
    assert_eq!(x.payload, [0; 64]);
    assert_eq!(x.record_crc32, nc_abi::record_crc32(&x));
}

// @spec NC-INGRESS-HASH-001, NC-INGRESS-HASH-002, NC-INGRESS-HASH-004
#[test]
fn edge_hashing_through_the_adapter() {
    let m = "layout: 1\nfields:\n  primary_value: { from: p, hash: xxh64 }\n  secondary_value: { from: s, hash: xxh64 }\n";
    let r = run("hash", m, b"{\"p\":\"Corner Grocer\",\"s\":\"12\"}\n{\"p\":\"\\u0041\",\"s\":12}\n{\"p\":-0,\"s\":0}\n{\"p\":1.5,\"s\":1}\n{\"p\":\"a\",\"s\":[1]}\n");
    let h = |b: &[u8]| xxhash_rust::xxh64::xxh64(b, 0);
    let d = r.data();
    assert_eq!(d[0].primary_value, h(b"Corner Grocer") as i64);
    assert_eq!(d[0].secondary_value, h(b"12"));
    assert_eq!(d[1].primary_value, h(b"A") as i64);
    assert_eq!(d[1].secondary_value, h(b"12"));
    assert_eq!(d[2].primary_value, d[2].secondary_value as i64);
    assert_eq!(d[2].secondary_value, h(b"0"));
    assert!(d.iter().any(|x| x.primary_value < 0), "some hash has its top bit set");
    let got: Vec<String> = r.rejects().lines().map(String::from).collect();
    assert_eq!(got, vec![
        "{\"source_index\":3,\"reason\":\"not_a_string\",\"target\":\"primary_value\"}",
        "{\"source_index\":4,\"reason\":\"not_a_string\",\"target\":\"secondary_value\"}",
    ]);
}

// @spec NC-INGRESS-HASH-005, NC-INGRESS-HASH-006, NC-INGRESS-HASH-007
#[test]
fn dense_interner_and_its_file() {
    let m = "layout: 1\nslot_count: 2\nfields:\n  domain_id: { from: a, intern: dense }\n";
    let r = run_with("intern", m, b"{\"a\":\"x\"}\n{\"a\":\"yy\"}\n{\"a\":\"x\"}\n{\"a\":\"zzz\"}\n{\"a\":\"yy\"}\n{\"a\":7}\n{\"a\":{}}\n", |c| c.barrier_every = Some(1), 64);
    assert_eq!(r.data().iter().map(|x| x.domain_id).collect::<Vec<_>>(), vec![0, 1, 0, 1]);
    let got: Vec<String> = r.rejects().lines().map(String::from).collect();
    assert_eq!(got, vec![
        "{\"source_index\":3,\"reason\":\"interner_full\",\"target\":\"domain_id\"}",
        "{\"source_index\":5,\"reason\":\"interner_full\",\"target\":\"domain_id\"}",
        "{\"source_index\":6,\"reason\":\"not_a_string\",\"target\":\"domain_id\"}",
    ]);
    // Entries: id, first_seen (record index: "yy" is record 2, after record 0 and its CHECKPOINT), len, bytes, CRC.
    let mut want = Vec::new();
    for (id, first, s) in [(0u32, 0u64, &b"x"[..]), (1, 2, b"yy")] {
        let mut e = Vec::new();
        e.extend_from_slice(&id.to_le_bytes());
        e.extend_from_slice(&first.to_le_bytes());
        e.extend_from_slice(&(s.len() as u32).to_le_bytes());
        e.extend_from_slice(s);
        let crc = crc32fast::hash(&e);
        e.extend_from_slice(&crc.to_le_bytes());
        want.extend(e);
    }
    assert_eq!(r.interner(), want);
    assert_eq!(r.src.stats().interned, 2);
}

// @spec NC-INGRESS-COAT-001, NC-INGRESS-COAT-003
#[test]
fn coat_check_appends_lines_and_writes_tickets() {
    let lines: [&[u8]; 3] = [b"{\"c\":1, \"x\":\"\xc3\xa9\"}", b"  {\"c\":2}\t", b"{\"c\":3}"];
    let input = [lines[0], b"\r\n", lines[1], b"\n", b"{\"c\":-1}\n", lines[2]].concat();
    let r = run("coat", COAT, &input);
    assert_eq!(r.slab(), [lines[0], lines[1], lines[2]].concat());
    let mut off = 0u64;
    for (x, l) in r.data().iter().zip(lines) {
        let t = CoatTicket::read(x);
        assert_eq!(t, CoatTicket { slab_offset: off, slab_len: l.len() as u32, slab_crc32: crc32fast::hash(l) });
        assert_eq!(x.payload_u64(0), off);
        assert_eq!(x.payload_u32(8), l.len() as u32);
        assert_eq!(x.payload_u32(12), crc32fast::hash(l));
        off += l.len() as u64;
    }
    assert_eq!(r.src.stats().slab_bytes, off);
}

// @spec NC-INGRESS-COAT-006
#[test]
fn coat_ticket_is_a_16_byte_pod() {
    assert_eq!(std::mem::size_of::<CoatTicket>(), 16);
    let t = CoatTicket { slab_offset: 0x0102_0304_0506_0708, slab_len: 0x1112_1314, slab_crc32: 0x2122_2324 };
    let b: &[u8] = bytemuck::bytes_of(&t);
    assert_eq!(b.len(), 16);
    let mut r = zeroed();
    r.payload[16] = 0xAA;
    t.write(&mut r);
    assert_eq!(&r.payload[0..8], &0x0102_0304_0506_0708u64.to_le_bytes());
    assert_eq!(&r.payload[8..12], &0x1112_1314u32.to_le_bytes());
    assert_eq!(&r.payload[12..16], &0x2122_2324u32.to_le_bytes());
    assert_eq!(r.payload[16], 0xAA);
    assert_eq!(CoatTicket::read(&r), t);
    assert_eq!(std::mem::offset_of!(CoatTicket, slab_offset), 0);
    assert_eq!(std::mem::offset_of!(CoatTicket, slab_len), 8);
    assert_eq!(std::mem::offset_of!(CoatTicket, slab_crc32), 12);
}

// @spec NC-INGRESS-REJ-001, NC-INGRESS-REJ-002
#[test]
fn reject_lines_and_no_record() {
    let m = "layout: 1\npayload:\n  - { offset: 0, width: 2, from: a, as: i16 }\n  - { offset: 2, width: 1, from: b }\n";
    let r = run("rej", m, b"{\"a\":1,\"b\":1}\nnope\n{\"a\":1,\"b\":256}\n");
    assert_eq!(r.rejects(), "{\"source_index\":1,\"reason\":\"invalid_json\",\"target\":null}\n{\"source_index\":2,\"reason\":\"out_of_range\",\"target\":\"payload[1]\"}\n");
    assert_eq!(r.data().len(), 1);
    assert_eq!(r.recs.len(), 2, "one data record and END_OF_STREAM");
    assert_eq!(r.src.stats().rejects, 2);
    // Without a rejects file the units are only counted.
    let r = run_with("rej2", m, b"x\n", |c| c.rejects = None, 64);
    assert_eq!(r.src.stats().rejects, 1);
    assert!(!r.dir.join("rejects.jsonl").exists());
}

fn kinds(recs: &[WireRecord]) -> String {
    recs.iter()
        .map(|r| match r.status_flag {
            status::NORMAL => 'd',
            status::CHECKPOINT => 'C',
            status::END_OF_STREAM => 'E',
            _ => '?',
        })
        .collect()
}

// @spec NC-INGRESS-BAR-001, NC-INGRESS-BAR-003, NC-INGRESS-BAR-004
#[test]
fn record_count_barriers_and_end_of_stream() {
    let m = "layout: 1\nfields:\n  timestamp_ns: { from: t, timestamp: epoch_ns }\n";
    let input = b"{\"t\":10}\n{\"t\":20}\nbad\n{\"t\":30}\n\n{\"t\":40}\n{\"t\":50}\n";
    let r = run_with("bar", m, input, |c| c.barrier_every = Some(2), 64);
    assert_eq!(kinds(&r.recs), "ddCddCdE");
    let cps: Vec<&WireRecord> = r.recs.iter().filter(|x| x.status_flag == status::CHECKPOINT).collect();
    for (k, cp) in cps.iter().enumerate() {
        let mut want = zeroed();
        want.status_flag = status::CHECKPOINT;
        want.sequence_id = k as u64 + 1;
        want.timestamp_ns = [20, 40][k];
        assert_eq!(**cp, want);
    }
    let mut eos = zeroed();
    eos.status_flag = status::END_OF_STREAM;
    eos.timestamp_ns = 50;
    assert_eq!(*r.recs.last().unwrap(), eos);
    assert_eq!(r.src.stats().records_control, 3);
    // No barrier is added before END_OF_STREAM, even when the count is due exactly at the end.
    let r = run_with("bar2", m, b"{\"t\":1}\n{\"t\":2}\n", |c| c.barrier_every = Some(2), 64);
    assert_eq!(kinds(&r.recs), "ddCE");
    // Without options there is no barrier; an empty source is END_OF_STREAM with timestamp 0.
    let r = run("bar3", m, b"{\"t\":1}\n{\"t\":2}\n");
    assert_eq!(kinds(&r.recs), "ddE");
    let mut r = run("bar4", m, b"\nbad\n");
    assert_eq!(r.recs, vec![{
        let mut e = zeroed();
        e.status_flag = status::END_OF_STREAM;
        e
    }]);
    let mut buf = vec![zeroed(); 4];
    assert_eq!(r.src.pull(&mut buf).unwrap(), 0);
    assert_eq!(r.src.pull(&mut buf).unwrap(), 0);
}

// @spec NC-INGRESS-BAR-002
#[test]
fn byte_budget_barriers() {
    // Units of 8 + 1 bytes ("{\"c\":1}" plus LF), 10 with CRLF; the BOM counts too.
    let input = b"\xEF\xBB\xBF{\"c\":1}\n{\"c\":2}\r\nbad\n\n{\"c\":3}\n{\"c\":4}\n{\"c\":5}";
    // Bytes: 3+8+1 = 12, then 8+2 = 10 (22 >= 20: CHECKPOINT), then 9, then 9 (18), then 8 (26 >= 20).
    let r = run_with("bytes", PLAIN, input, |c| c.barrier_bytes = Some(20), 64);
    assert_eq!(kinds(&r.recs), "ddCdddCE");
    // Budget 25 alone: 12, 22, 31 (CHECKPOINT), then 9, 17.
    let r = run_with("bytes2", PLAIN, input, |c| c.barrier_bytes = Some(25), 64);
    assert_eq!(kinds(&r.recs), "dddCddE");
    // With both set, whichever is due first places the barrier and both restart: the count
    // barrier after c2 restarts the byte counter, so the budget is never reached.
    let r = run_with("bytes3", PLAIN, input, |c| {
        c.barrier_bytes = Some(25);
        c.barrier_every = Some(2);
    }, 64);
    assert_eq!(kinds(&r.recs), "ddCddCdE");
    // Budget 11 with count 3: the byte barrier after c1 restarts the count.
    let r = run_with("bytes4", PLAIN, input, |c| {
        c.barrier_bytes = Some(11);
        c.barrier_every = Some(3);
    }, 64);
    assert_eq!(kinds(&r.recs), "dCddCddCE");
}

// @spec NC-INGRESS-BAR-005
#[test]
fn a_pull_ends_at_its_checkpoint() {
    let input = b"{\"c\":1}\n{\"c\":2}\n{\"c\":3}\n{\"c\":4}\n{\"c\":5}\n";
    let dir = scratch("pullcp");
    let m = Mapping::from_yaml(PLAIN).unwrap();
    let cfg = IngressConfig { barrier_every: Some(2), ..Default::default() };
    let mut src = JsonlSource::open(m, JsonlInput::File(write(&dir, "in.jsonl", input)), cfg).unwrap();
    let mut buf = vec![zeroed(); 100];
    let mut sizes = Vec::new();
    loop {
        let n = src.pull(&mut buf).unwrap();
        if n == 0 {
            break;
        }
        assert!(buf[..n - 1].iter().all(|r| r.status_flag != status::CHECKPOINT));
        sizes.push(n);
    }
    assert_eq!(sizes, vec![3, 3, 2]);
}

// @spec NC-INGRESS-BAR-007
#[test]
fn sidecar_offset_covers_the_records_returned() {
    let input = b"{\"c\":1}\n{\"c\":22}\nbad\n{\"c\":333}\n";
    let dir = scratch("sidecar");
    let m = Mapping::from_yaml(COAT).unwrap();
    let cfg = IngressConfig { slab: Some(dir.join("slab.bin")), barrier_every: Some(1), ..Default::default() };
    let mut src = JsonlSource::open(m, JsonlInput::File(write(&dir, "in.jsonl", input)), cfg).unwrap();
    Source::restore_sidecar(&mut src, 0).unwrap();
    let mut buf = vec![zeroed(); 100];
    let mut seen = Vec::new();
    while Source::pull(&mut src, &mut buf).unwrap() > 0 {
        seen.push(Source::sidecar_offset(&src));
    }
    assert_eq!(seen, vec![7, 15, 24, 24]);
    assert_eq!(read(&dir.join("slab.bin")).len(), 24);
    // Without coat check it is 0.
    let mut plain = JsonlSource::open(Mapping::from_yaml(PLAIN).unwrap(), JsonlInput::File(dir.join("in.jsonl")), IngressConfig::default()).unwrap();
    drain(&mut plain, 8);
    assert_eq!(Source::sidecar_offset(&plain), 0);
}

// @spec NC-INGRESS-SRC-009
#[test]
fn len_records_is_unknown() {
    let dir = scratch("len");
    let src = JsonlSource::open(Mapping::from_yaml(PLAIN).unwrap(), JsonlInput::File(write(&dir, "in.jsonl", b"{\"c\":1}\n")), IngressConfig::default()).unwrap();
    assert_eq!(Source::len_records(&src), None);
}

// The batch size of the pulls does not change the stream.
// @spec NC-INGRESS-BAR-005
#[test]
fn batch_size_does_not_change_the_stream() {
    let mut input = Vec::new();
    for i in 0..50 {
        input.extend_from_slice(format!("{{\"c\":{}}}\n", i % 7).as_bytes());
        if i % 9 == 0 {
            input.extend_from_slice(b"bad\n");
        }
    }
    let base = run_with("batch1", COAT, &input, |c| c.barrier_every = Some(4), 1);
    for b in [2, 3, 7, 100] {
        let r = run_with("batchn", COAT, &input, |c| c.barrier_every = Some(4), b);
        assert_eq!(bytes_of(&r.recs), bytes_of(&base.recs));
        assert_eq!(r.slab(), base.slab());
        assert_eq!(r.rejects(), base.rejects());
    }
}
