//! `mapping.yaml` validity (`ingress-design.md` §2.5).
use nc_ingress::Mapping;

fn rule_of(yaml: &str) -> String {
    let e = Mapping::from_yaml(yaml).expect_err(yaml);
    assert_eq!(e.code, "NC-E-MAPPING", "{yaml}");
    assert_eq!(e.exit_code, 64);
    let r = e.detail.split(':').next().unwrap().to_string();
    r
}

fn ok(yaml: &str) -> Mapping {
    Mapping::from_yaml(yaml).unwrap_or_else(|e| panic!("{yaml}\n{e}"))
}

// @spec NC-INGRESS-MAP-001
#[test]
fn each_validity_rule_is_named() {
    let cases: &[(&str, &str)] = &[
        // 1: invalid YAML or a value of the wrong YAML type.
        ("layout: [1\n", "rule 1"),
        ("- a\n- b\n", "rule 1"),
        ("layout: 1\nlayout: 2\n", "rule 1"),
        ("layout: true\n", "rule 1"),
        ("layout: 1\ncoat_check: yes\n", "rule 1"),
        ("layout: 1\nslot_count: ten\n", "rule 1"),
        ("layout: 1\nfields: [a]\n", "rule 1"),
        ("layout: 1\nfields:\n  domain_id: d\n", "rule 1"),
        ("layout: 1\nfields:\n  domain_id: { from: 7 }\n", "rule 1"),
        ("layout: 1\npayload: { a: 1 }\n", "rule 1"),
        // 2: unknown key at any level.
        ("layout: 1\nversion: 2\n", "rule 2"),
        ("layout: 1\nfields:\n  amount: { from: a }\n", "rule 2"),
        ("layout: 1\nfields:\n  domain_id: { from: a, default: 0 }\n", "rule 2"),
        ("layout: 1\npayload:\n  - { offset: 16, width: 4, from: a, scale: 2 }\n", "rule 2"),
        // 3: layout.
        ("slot_count: 4\n", "rule 3"),
        ("layout: fraud\n", "rule 3"),
        ("layout: 0\n", "rule 3"),
        ("layout: 6\n", "rule 3"),
        ("layout: 127\n", "rule 3"),
        ("layout: 256\n", "rule 3"),
        ("layout: \"1\"\n", "rule 3"),
        ("layout: 0o1\n", "rule 3"),
        ("layout: +1\n", "rule 3"),
        ("layout: 1.0\n", "rule 3"),
        // 4: slot_count.
        ("layout: 1\nslot_count: 0\n", "rule 4"),
        ("layout: 1\nslot_count: 4294967297\n", "rule 4"),
        ("layout: 1\nslot_count: -1\n", "rule 4"),
        // 5: expression structure.
        ("layout: 1\nfields:\n  domain_id: { as: u32 }\n", "rule 5"),
        ("layout: 1\nfields:\n  sequence_id: { sequence: auto, from: a }\n", "rule 5"),
        ("layout: 1\nfields:\n  primary_value: { from: a, as: i64, hash: xxh64 }\n", "rule 5"),
        ("layout: 1\npayload:\n  - { offset: 16, width: 8 }\n", "rule 5"),
        // 6: a transform not allowed for its target, or a wrong `as:` type.
        ("layout: 1\nfields:\n  domain_id: { from: a, hash: xxh64 }\n", "rule 6"),
        ("layout: 1\nfields:\n  domain_id: { from: a, as: u64 }\n", "rule 6"),
        ("layout: 1\nfields:\n  category_code: { from: a, as: i16 }\n", "rule 6"),
        ("layout: 1\nfields:\n  primary_value: { from: a, timestamp: epoch_s }\n", "rule 6"),
        ("layout: 1\nfields:\n  timestamp_ns: { from: a, timestamp: epoch_us }\n", "rule 6"),
        ("layout: 1\nfields:\n  secondary_value: { from: a, hash: md5 }\n", "rule 6"),
        ("layout: 1\nfields:\n  timestamp_ns: { sequence: auto }\n", "rule 6"),
        ("layout: 1\nfields:\n  sequence_id: { sequence: manual }\n", "rule 6"),
        ("layout: 1\nfields:\n  category_code: { from: a, as: f32 }\n", "rule 6"),
        ("layout: 1\npayload:\n  - { offset: 16, width: 4, from: a, as: u64 }\n", "rule 6"),
        ("layout: 1\npayload:\n  - { offset: 16, width: 4, from: a, hash: xxh64 }\n", "rule 6"),
        ("layout: 1\npayload:\n  - { offset: 16, width: 8, from: a, timestamp: epoch_s }\n", "rule 6"),
        // 7: intern without slot_count.
        ("layout: 1\nfields:\n  domain_id: { from: a, intern: dense }\n", "rule 7"),
        // 8: payload width, end, overlap.
        ("layout: 1\npayload:\n  - { offset: 16, width: 3, from: a }\n", "rule 8"),
        ("layout: 1\npayload:\n  - { offset: 60, width: 8, from: a }\n", "rule 8"),
        ("layout: 1\npayload:\n  - { offset: 16, width: 8, from: a }\n  - { offset: 20, width: 4, from: b }\n", "rule 8"),
        // 9: coat check and an entry below offset 16.
        ("layout: 1\ncoat_check: true\npayload:\n  - { offset: 8, width: 8, from: a }\n", "rule 9"),
        ("layout: 1\npayload:\n  - { offset: 15, width: 1, from: a }\ncoat_check: true\n", "rule 9"),
        // 10: an empty path segment.
        ("layout: 1\nfields:\n  domain_id: { from: a..b }\n", "rule 10"),
        ("layout: 1\nfields:\n  domain_id: { from: .a }\n", "rule 10"),
        ("layout: 1\nfields:\n  domain_id: { from: \"a.\" }\n", "rule 10"),
        ("layout: 1\nfields:\n  domain_id: { from: \"\" }\n", "rule 10"),
        ("layout: 1\npayload:\n  - { offset: 16, width: 8, from: x..y }\n", "rule 10"),
    ];
    for (yaml, want) in cases {
        assert_eq!(rule_of(yaml), *want, "{yaml}");
    }
}

// @spec NC-INGRESS-MAP-001
#[test]
fn the_first_offending_node_in_document_order_decides() {
    // Two broken nodes: the one written first is reported.
    let a = "layout: 1\nfields:\n  domain_id: { from: a..b }\n  category_code: { from: c, as: u8 }\n";
    assert_eq!(rule_of(a), "rule 10");
    let b = "layout: 1\nfields:\n  category_code: { from: c, as: u8 }\n  domain_id: { from: a..b }\n";
    assert_eq!(rule_of(b), "rule 6");
    let c = "layout: 1\npayload:\n  - { offset: 16, width: 3, from: a }\nbogus: 1\n";
    assert_eq!(rule_of(c), "rule 8");
    let d = "bogus: 1\nlayout: 9\n";
    assert_eq!(rule_of(d), "rule 2");
}

// @spec NC-INGRESS-MAP-001, NC-INGRESS-MAP-015
#[test]
fn every_allowed_expression_loads() {
    let m = ok("layout: fraud_auth\nslot_count: 1000000\ncoat_check: true\nfields:\n  sequence_id:     { sequence: auto }\n  timestamp_ns:    { from: ts, timestamp: rfc3339 }\n  domain_id:       { from: account_uuid, intern: dense }\n  category_code:   { from: mcc, as: u16 }\n  primary_value:   { from: amount_cents, as: i64 }\n  secondary_value: { from: merchant.name, hash: xxh64 }\n");
    assert_eq!(m.layout_id(), 1);
    assert_eq!(m.slot_count(), Some(1_000_000));
    assert!(m.coat_check() && m.interns());
    let m = ok("layout: 0x81\ncoat_check: true\nfields:\n  domain_id:     { from: device_id, as: u32 }\n  timestamp_ns:  { from: t_ms, timestamp: epoch_ms }\npayload:\n  - { offset: 16, width: 4, from: reading.channel, as: u32 }\n  - { offset: 24, width: 8, from: reading.sensor_name, hash: xxh64 }\n");
    assert_eq!(m.layout_id(), 0x81);
    for (name, id) in [("fraud_auth", 1), ("lob_order", 2), ("ecs_command", 3), ("clearing_auth", 4), ("clearing_settle", 5), ("1", 1), ("5", 5), ("128", 128), ("255", 255), ("0xff", 255), ("0x80", 128)] {
        assert_eq!(ok(&format!("layout: {name}\n")).layout_id(), id, "{name}");
    }
    for ts in ["rfc3339", "epoch_s", "epoch_ms", "epoch_ns"] {
        ok(&format!("layout: 1\nfields:\n  timestamp_ns: {{ from: t, timestamp: {ts} }}\n"));
    }
    for (t, ty) in [("sequence_id", "u64"), ("timestamp_ns", "u64"), ("domain_id", "u32"), ("category_code", "u16"), ("primary_value", "i64"), ("secondary_value", "u64")] {
        ok(&format!("layout: 1\nfields:\n  {t}: {{ from: a, as: {ty} }}\n"));
        ok(&format!("layout: 1\nfields:\n  {t}: {{ from: a }}\n"));
    }
    ok("layout: 1\nfields:\n  secondary_value: { from: a, hash: xxh64 }\n  primary_value: { from: b, hash: xxh64 }\n");
    for (w, tys) in [(1, ["u8", "i8"]), (2, ["u16", "i16"]), (4, ["u32", "i32"]), (8, ["u64", "i64"])] {
        for ty in tys {
            ok(&format!("layout: 1\npayload:\n  - {{ offset: 0, width: {w}, from: a, as: {ty} }}\n"));
        }
        ok(&format!("layout: 1\npayload:\n  - {{ offset: {}, width: {w}, from: a }}\n", 64 - w));
    }
    ok("layout: 1\npayload:\n  - { offset: 56, width: 8, from: a, hash: xxh64 }\n");
    ok("layout: 1\nslot_count: 4294967296\n");
    ok("layout: 1\ncoat_check: false\npayload:\n  - { offset: 0, width: 8, from: a }\n  - { offset: 8, width: 8, from: b }\n");
}

// @spec NC-INGRESS-MAP-015
#[test]
fn every_other_expression_is_rejected() {
    let targets = ["sequence_id", "timestamp_ns", "domain_id", "category_code", "primary_value", "secondary_value"];
    let allowed = |t: &str, e: &str| -> bool {
        matches!(
            (t, e),
            ("sequence_id", "as: u64" | "sequence: auto")
                | ("timestamp_ns", "as: u64" | "timestamp: rfc3339" | "timestamp: epoch_s" | "timestamp: epoch_ms" | "timestamp: epoch_ns")
                | ("domain_id", "as: u32" | "intern: dense")
                | ("category_code", "as: u16")
                | ("primary_value", "as: i64" | "hash: xxh64")
                | ("secondary_value", "as: u64" | "hash: xxh64")
        )
    };
    let mut exprs: Vec<String> = ["u8", "i8", "u16", "i16", "u32", "i32", "u64", "i64"].iter().map(|t| format!("as: {t}")).collect();
    exprs.extend(["timestamp: rfc3339", "timestamp: epoch_s", "timestamp: epoch_ms", "timestamp: epoch_ns", "hash: xxh64", "intern: dense"].map(String::from));
    for t in targets {
        for e in &exprs {
            let yaml = format!("layout: 1\nslot_count: 8\nfields:\n  {t}: {{ from: a, {e} }}\n");
            if allowed(t, e) {
                ok(&yaml);
            } else {
                assert_eq!(rule_of(&yaml), "rule 6", "{yaml}");
            }
        }
        let seq = format!("layout: 1\nfields:\n  {t}: {{ sequence: auto }}\n");
        if t == "sequence_id" {
            ok(&seq);
        } else {
            assert_eq!(rule_of(&seq), "rule 6", "{seq}");
        }
    }
}
