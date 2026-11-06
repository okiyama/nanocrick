//! `nc-ingest` (`ingress-design.md` §8), determinism (§10) and the zero-ETL round trip.
mod common;
use common::*;
use nc_core::pipeline::Source;
use nc_ingress::{IngressConfig, JsonlInput, JsonlSource, Mapping};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_nc-ingest");

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name)
}

struct Out {
    code: i32,
    stop: serde_json::Value,
    stop_text: String,
}

fn ingest_in(cwd: &Path, args: &[&str], stdin: Option<&[u8]>) -> Out {
    let mut cmd = Command::new(BIN);
    cmd.args(args).current_dir(cwd).stdout(Stdio::null()).stderr(Stdio::piped());
    cmd.stdin(if stdin.is_some() { Stdio::piped() } else { Stdio::null() });
    let mut child = cmd.spawn().unwrap();
    if let Some(b) = stdin {
        use std::io::Write;
        child.stdin.take().unwrap().write_all(b).unwrap();
    }
    let o = child.wait_with_output().unwrap();
    let err = String::from_utf8(o.stderr).unwrap();
    let last = err.lines().last().unwrap_or("").to_string();
    Out { code: o.status.code().unwrap(), stop: serde_json::from_str(&last).unwrap_or_else(|_| panic!("stop line: {err}")), stop_text: last }
}

fn ingest(args: &[&str]) -> Out {
    ingest_in(Path::new("."), args, None)
}

fn p(x: &Path) -> &str {
    x.to_str().unwrap()
}


/// The keys of a compact JSON object line in written order.
fn key_order(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut de = serde_json::Deserializer::from_str(line);
    struct V<'a>(&'a mut Vec<String>);
    impl<'de> serde::de::Visitor<'de> for V<'_> {
        type Value = ();
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("object")
        }
        fn visit_map<A: serde::de::MapAccess<'de>>(self, mut m: A) -> Result<(), A::Error> {
            while let Some((k, _)) = m.next_entry::<String, serde::de::IgnoredAny>()? {
                self.0.push(k);
            }
            Ok(())
        }
    }
    serde::Deserializer::deserialize_map(&mut de, V(&mut out)).unwrap();
    out
}

const TRANSCODE_KEYS: [&str; 8] = ["code", "units_in", "records_out", "rejects", "records_control", "slab_bytes", "interned", "elapsed_ns"];
const EMIT_KEYS: [&str; 5] = ["code", "records_in", "alerts_out", "unclaimed", "elapsed_ns"];

struct Transcoded {
    dir: PathBuf,
    out: Out,
}

fn transcode(dir: &Path, extra: &[&str]) -> Transcoded {
    let mut args = vec!["transcode", "--mapping", p(&fixture("mapping.yaml")).to_owned().leak(), "--in", p(&fixture("auth.jsonl")).to_owned().leak(), "--format", "jsonl"];
    let o = |n: &str| p(&dir.join(n)).to_owned().leak() as &str;
    args.extend(["--out", o("ingress.bin"), "--slab", o("slab.bin"), "--interner", o("interner.bin"), "--rejects", o("rejects.jsonl")]);
    args.extend_from_slice(extra);
    let out = ingest(&args);
    Transcoded { dir: dir.to_path_buf(), out }
}

// @spec NC-INGRESS-CLI-001, NC-INGRESS-CLI-005
#[test]
fn transcode_writes_the_adapter_stream_and_a_stop_line() {
    let dir = scratch("cli-tx");
    let t = transcode(&dir, &["--barrier-every", "4"]);
    assert_eq!(t.out.code, 0, "{}", t.out.stop_text);
    // The library adapter after seek(0), restore_sidecar(0), through END_OF_STREAM.
    let lib = scratch("cli-tx-lib");
    let m = Mapping::from_yaml(&read_str(&fixture("mapping.yaml"))).unwrap();
    let cfg = IngressConfig { slab: Some(lib.join("s")), interner: Some(lib.join("i")), rejects: Some(lib.join("r")), barrier_every: Some(4), barrier_bytes: None };
    let mut src = JsonlSource::open(m, JsonlInput::File(fixture("auth.jsonl")), cfg).unwrap();
    src.seek(0).unwrap();
    src.restore_sidecar(0).unwrap();
    let recs = drain(&mut src, 64);
    assert_eq!(read(&dir.join("ingress.bin")), bytes_of(&recs));
    assert_eq!(recs.last().unwrap().status_flag, nc_abi::status::END_OF_STREAM);
    assert_eq!(read(&dir.join("slab.bin")), read(&lib.join("s")));
    assert_eq!(read(&dir.join("interner.bin")), read(&lib.join("i")));
    assert_eq!(read(&dir.join("rejects.jsonl")), read(&lib.join("r")));
    // The stop line.
    assert_eq!(key_order(&t.out.stop_text), TRANSCODE_KEYS);
    let s = &t.out.stop;
    assert_eq!(s["code"], "NC-OK");
    assert_eq!(s["units_in"], 20);
    assert_eq!(s["records_out"], 17);
    assert_eq!(s["rejects"], 3);
    assert_eq!(s["records_control"], 5);
    assert_eq!(s["slab_bytes"], read(&dir.join("slab.bin")).len() as u64);
    assert_eq!(s["interned"], 6);
    assert!(s["elapsed_ns"].is_u64());
    // Standard input gives the same stream.
    let sd = scratch("cli-stdin");
    let o = |n: &str| p(&sd.join(n)).to_owned();
    let (a, b, c, d) = (o("ingress.bin"), o("slab.bin"), o("interner.bin"), o("rejects.jsonl"));
    let mp = p(&fixture("mapping.yaml")).to_owned();
    let out = ingest_in(&sd, &["transcode", "--mapping", &mp, "--in", "-", "--format", "jsonl", "--out", &a, "--slab", &b, "--interner", &c, "--rejects", &d, "--barrier-every", "4"], Some(&read(&fixture("auth.jsonl"))));
    assert_eq!(out.code, 0, "{}", out.stop_text);
    assert_eq!(read(&sd.join("ingress.bin")), bytes_of(&recs));
}

// @spec NC-INGRESS-CLI-005
#[test]
fn transcode_stop_line_on_failure() {
    let o = ingest(&["transcode", "--bogus", "x"]);
    assert_eq!(o.code, 64);
    assert_eq!(key_order(&o.stop_text), TRANSCODE_KEYS);
    assert_eq!(o.stop["code"], "NC-E-USAGE");
    assert_eq!(o.stop["units_in"], 0);
}

// @spec NC-INGRESS-CLI-002
#[test]
fn sidecar_flags_must_match_the_mapping() {
    let dir = scratch("cli-side");
    let coat = write(&dir, "coat.yaml", "layout: 1\ncoat_check: true\n");
    let plain = write(&dir, "plain.yaml", "layout: 1\n");
    let intern = write(&dir, "intern.yaml", "layout: 1\nslot_count: 4\nfields:\n  domain_id: { from: a, intern: dense }\n");
    // The input does not exist, so a 64 shows the rule is checked before any input is read.
    let missing = p(&dir.join("missing.jsonl")).to_owned();
    let out = p(&dir.join("o.bin")).to_owned();
    let slab = p(&dir.join("s.bin")).to_owned();
    let inn = p(&dir.join("i.bin")).to_owned();
    for (m, extra) in [(&coat, vec![]), (&plain, vec!["--slab", slab.as_str()]), (&intern, vec![]), (&plain, vec!["--interner", inn.as_str()])] {
        let mut args = vec!["transcode", "--mapping", p(m), "--in", &missing, "--format", "jsonl", "--out", &out];
        args.extend(extra);
        let o = ingest(&args);
        assert_eq!((o.code, o.stop["code"].as_str().unwrap()), (64, "NC-E-USAGE"), "{args:?}");
    }
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 3, "no output written");
}

// @spec NC-INGRESS-CLI-003
#[test]
fn outputs_are_written_as_tmp_and_renamed() {
    let dir = scratch("cli-tmp");
    // Existing outputs that are hard links to a witness: an in-place write would change it.
    let witness = write(&dir, "witness", b"old");
    for f in ["ingress.bin", "slab.bin", "interner.bin", "rejects.jsonl"] {
        std::fs::hard_link(&witness, dir.join(f)).unwrap();
    }
    let t = transcode(&dir, &[]);
    assert_eq!(t.out.code, 0);
    assert_eq!(read(&witness), b"old");
    assert!(read(&dir.join("ingress.bin")).len() > 128);
    let names: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    assert!(names.iter().all(|n| !n.ends_with(".tmp")), "{names:?}");
    // emit likewise.
    std::fs::hard_link(&witness, dir.join("alerts.jsonl")).unwrap();
    std::fs::hard_link(&witness, dir.join("unclaimed.jsonl")).unwrap();
    let (eg, sl, al, un) = (p(&dir.join("ingress.bin")).to_owned(), p(&dir.join("slab.bin")).to_owned(), p(&dir.join("alerts.jsonl")).to_owned(), p(&dir.join("unclaimed.jsonl")).to_owned());
    let o = ingest(&["emit", "--egress", &eg, "--slab", &sl, "--out", &al, "--unclaimed", &un]);
    assert_eq!(o.code, 0, "{}", o.stop_text);
    assert_eq!(read(&witness), b"old");
    assert!(!read(&dir.join("unclaimed.jsonl")).is_empty());
}

// @spec NC-INGRESS-CLI-004
#[test]
fn a_failed_command_removes_its_tmp_files_and_keeps_existing_outputs() {
    let dir = scratch("cli-fail");
    for f in ["ingress.bin", "slab.bin", "interner.bin", "rejects.jsonl"] {
        write(&dir, f, b"previous");
    }
    // Reading /proc/self/mem at offset 0 fails with EIO after the outputs were created.
    let o = |n: &str| p(&dir.join(n)).to_owned();
    let (a, b, c, d) = (o("ingress.bin"), o("slab.bin"), o("interner.bin"), o("rejects.jsonl"));
    let mp = p(&fixture("mapping.yaml")).to_owned();
    let out = ingest(&["transcode", "--mapping", &mp, "--in", "/proc/self/mem", "--format", "jsonl", "--out", &a, "--slab", &b, "--interner", &c, "--rejects", &d]);
    assert_eq!((out.code, out.stop["code"].as_str().unwrap()), (74, "NC-E-IO"), "{}", out.stop_text);
    let mut names: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    assert_eq!(names, ["ingress.bin", "interner.bin", "rejects.jsonl", "slab.bin"]);
    for f in names {
        assert_eq!(read(&dir.join(&f)), b"previous", "{f}");
    }
}

// @spec NC-INGRESS-CLI-006
#[test]
fn emit_stop_line() {
    let dir = scratch("cli-emit-stop");
    let t = transcode(&dir, &[]);
    assert_eq!(t.out.code, 0);
    let (eg, sl, al) = (p(&dir.join("ingress.bin")).to_owned(), p(&dir.join("slab.bin")).to_owned(), p(&dir.join("alerts.jsonl")).to_owned());
    let o = ingest(&["emit", "--egress", &eg, "--slab", &sl, "--out", &al]);
    assert_eq!(o.code, 0);
    assert_eq!(key_order(&o.stop_text), EMIT_KEYS);
    // The ingress records are NORMAL, not ALERT: all unclaimed (counted only).
    assert_eq!((o.stop["records_in"].as_u64(), o.stop["alerts_out"].as_u64(), o.stop["unclaimed"].as_u64()), (Some(18), Some(0), Some(18)));
    assert!(o.stop["elapsed_ns"].is_u64());
    let o = ingest(&["emit", "--egress", &eg]);
    assert_eq!(o.code, 64);
    assert_eq!(key_order(&o.stop_text), EMIT_KEYS);
}

// @spec NC-INGRESS-CLI-007
#[test]
fn the_first_failing_check_decides_the_exit() {
    let dir = scratch("cli-order");
    let bad_mapping = write(&dir, "bad.yaml", "layout: 99\n");
    let coat = write(&dir, "coat.yaml", "layout: 1\ncoat_check: true\n");
    let none = p(&dir.join("none")).to_owned();
    let out = p(&dir.join("o.bin")).to_owned();
    let noparent = p(&dir.join("nodir/o.bin")).to_owned();
    let notparquet = write(&dir, "x.parquet", b"not parquet at all");
    let pq = p(&notparquet).to_owned();
    let cases: Vec<(Vec<&str>, i32, &str)> = vec![
        // Usage beats a missing mapping.
        (vec!["transcode", "--mapping", &none, "--in", &none, "--format", "csv", "--out", &out], 64, "NC-E-USAGE"),
        // A missing mapping beats a missing input.
        (vec!["transcode", "--mapping", &none, "--in", &none, "--format", "jsonl", "--out", &out], 66, "NC-E-INPUT-MISSING"),
        // An invalid mapping beats a mapping-dependent flag rule and a missing input.
        (vec!["transcode", "--mapping", p(&bad_mapping), "--in", &none, "--format", "jsonl", "--out", &out, "--slab", &out], 64, "NC-E-MAPPING"),
        // A mapping-dependent flag rule beats a missing input.
        (vec!["transcode", "--mapping", p(&coat), "--in", &none, "--format", "jsonl", "--out", &out], 64, "NC-E-USAGE"),
        // A missing input beats a missing output parent.
        (vec!["transcode", "--mapping", p(&coat), "--in", &none, "--format", "jsonl", "--out", &noparent, "--slab", &out], 66, "NC-E-INPUT-MISSING"),
        // A missing output parent beats a bad Parquet file.
        (vec!["transcode", "--mapping", p(&coat), "--in", &pq, "--format", "parquet", "--out", &noparent, "--slab", &out], 74, "NC-E-IO"),
        (vec!["transcode", "--mapping", p(&coat), "--in", &pq, "--format", "parquet", "--out", &out, "--slab", &out], 65, "NC-E-INGEST-SCHEMA"),
        // emit: usage, then missing inputs, then output parents.
        (vec!["emit", "--egress", &none, "--slab", &none], 64, "NC-E-USAGE"),
        (vec!["emit", "--egress", &none, "--slab", &none, "--out", &noparent], 66, "NC-E-INPUT-MISSING"),
    ];
    for (args, code, name) in cases {
        let o = ingest(&args);
        assert_eq!((o.code, o.stop["code"].as_str().unwrap()), (code, name), "{args:?}: {}", o.stop_text);
    }
}

// @spec NC-INGRESS-CLI-008
#[test]
fn rejects_and_unclaimed_records_are_not_errors() {
    let dir = scratch("cli-allrej");
    let mapping = write(&dir, "m.yaml", "layout: 1\ncoat_check: true\nfields:\n  category_code: { from: c }\n");
    let input = write(&dir, "in.jsonl", b"x\n{\"c\":-1}\n[]\n");
    let (out, slab) = (p(&dir.join("o.bin")).to_owned(), p(&dir.join("s.bin")).to_owned());
    let o = ingest(&["transcode", "--mapping", p(&mapping), "--in", p(&input), "--format", "jsonl", "--out", &out, "--slab", &slab]);
    assert_eq!((o.code, o.stop["code"].as_str().unwrap()), (0, "NC-OK"));
    assert_eq!((o.stop["rejects"].as_u64(), o.stop["records_out"].as_u64()), (Some(3), Some(0)));
    let al = p(&dir.join("a.jsonl")).to_owned();
    let o = ingest(&["emit", "--egress", &out, "--slab", &slab, "--out", &al]);
    assert_eq!((o.code, o.stop["code"].as_str().unwrap(), o.stop["unclaimed"].as_u64()), (0, "NC-OK", Some(1)));
}

// @spec NC-INGRESS-CLI-009
#[test]
fn an_invalid_mapping_exits_64_mapping() {
    let dir = scratch("cli-map");
    let out = p(&dir.join("o.bin")).to_owned();
    for text in ["layout: [\n", "layout: 1\nfields:\n  domain_id: { from: a..b }\n", "nope: 1\n", "\u{feff}\u{0}"] {
        let m = write(&dir, "m.yaml", text);
        let o = ingest(&["transcode", "--mapping", p(&m), "--in", p(&m), "--format", "jsonl", "--out", &out]);
        assert_eq!((o.code, o.stop["code"].as_str().unwrap()), (64, "NC-E-MAPPING"), "{text:?}");
    }
    let m = write(&dir, "m.yaml", [0xFFu8, 0xFE]);
    let o = ingest(&["transcode", "--mapping", p(&m), "--in", p(&m), "--format", "jsonl", "--out", &out]);
    assert_eq!((o.code, o.stop["code"].as_str().unwrap()), (64, "NC-E-MAPPING"));
}

// @spec NC-INGRESS-CLI-010
#[test]
fn missing_inputs_exit_66() {
    let dir = scratch("cli-missing");
    let mapping = write(&dir, "m.yaml", "layout: 1\n");
    let file = write(&dir, "f", b"");
    let none = p(&dir.join("none")).to_owned();
    let out = p(&dir.join("o")).to_owned();
    let cases: Vec<Vec<&str>> = vec![
        vec!["transcode", "--mapping", &none, "--in", p(&file), "--format", "jsonl", "--out", &out],
        vec!["transcode", "--mapping", p(&mapping), "--in", &none, "--format", "jsonl", "--out", &out],
        vec!["transcode", "--mapping", p(&mapping), "--in", &none, "--format", "parquet", "--out", &out],
        vec!["emit", "--egress", &none, "--slab", p(&file), "--out", &out],
        vec!["emit", "--egress", p(&file), "--slab", &none, "--out", &out],
        vec!["emit", "--egress", p(&file), "--slab", p(&file), "--out", &out, "--savepoint", &none],
    ];
    for args in cases {
        let o = ingest(&args);
        assert_eq!((o.code, o.stop["code"].as_str().unwrap()), (66, "NC-E-INPUT-MISSING"), "{args:?}");
    }
    assert!(!dir.join("o").exists());
}

// @spec NC-INGRESS-CLI-011
#[test]
fn a_missing_output_parent_exits_74() {
    let dir = scratch("cli-parent");
    let mapping = write(&dir, "m.yaml", "layout: 1\nslot_count: 2\ncoat_check: true\nfields:\n  domain_id: { from: a, intern: dense }\n");
    let input = write(&dir, "in.jsonl", b"{\"a\":1}\n");
    let ok = |n: &str| p(&dir.join(n)).to_owned();
    let bad = |n: &str| p(&dir.join("nodir").join(n)).to_owned();
    for which in 0..4 {
        let f = |i: usize, n: &str| if i == which { bad(n) } else { ok(n) };
        let (o1, s, i, r) = (f(0, "o.bin"), f(1, "s.bin"), f(2, "i.bin"), f(3, "r.jsonl"));
        let o = ingest(&["transcode", "--mapping", p(&mapping), "--in", p(&input), "--format", "jsonl", "--out", &o1, "--slab", &s, "--interner", &i, "--rejects", &r]);
        assert_eq!((o.code, o.stop["code"].as_str().unwrap()), (74, "NC-E-IO"), "output {which}");
        assert_eq!(o.stop["units_in"], 0, "no input record is read");
    }
    let good = transcode(&scratch("cli-parent2"), &[]);
    let (eg, sl) = (p(&good.dir.join("ingress.bin")).to_owned(), p(&good.dir.join("slab.bin")).to_owned());
    for (a, u) in [(bad("a"), ok("u")), (ok("a"), bad("u"))] {
        let o = ingest(&["emit", "--egress", &eg, "--slab", &sl, "--out", &a, "--unclaimed", &u]);
        assert_eq!((o.code, o.stop["code"].as_str().unwrap(), o.stop["records_in"].as_u64()), (74, "NC-E-IO", Some(0)));
    }
    let names: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    assert_eq!(names.len(), 2, "{names:?}");
}

// @spec NC-INGRESS-CLI-012
#[test]
fn usage_errors_come_before_the_mapping_is_read() {
    let none = "/nonexistent/m.yaml";
    let cases: Vec<Vec<&str>> = vec![
        vec![],
        vec!["frobnicate"],
        vec!["transcode", "--mapping", none, "--in", "x", "--format", "jsonl", "--out", "o", "--extra", "1"],
        vec!["transcode", "--mapping", none, "--in", "x", "--format", "jsonl"],
        vec!["transcode", "--mapping", none, "--in", "x", "--out", "o"],
        vec!["transcode", "--mapping", none, "--mapping", none, "--in", "x", "--format", "jsonl", "--out", "o"],
        vec!["transcode", "--mapping", none, "--in", "-", "--format", "parquet", "--out", "o"],
        vec!["transcode", "--mapping", none, "--in", "x", "--format", "jsonl", "--out", "o", "--barrier-every", "0"],
        vec!["transcode", "--mapping", none, "--in", "x", "--format", "jsonl", "--out", "o", "--barrier-every", "x"],
        vec!["transcode", "--mapping", none, "--in", "x", "--format", "jsonl", "--out", "o", "--barrier-bytes", "-1"],
        vec!["transcode", "--mapping", none, "--in", "x", "--format", "jsonl", "--out", "o", "--barrier-bytes", "+5"],
        vec!["transcode", "--mapping", none, "--in", "x", "--format", "jsonl", "--out", "o", "--barrier-bytes"],
        vec!["transcode", "--mapping", none, "stray", "--in", "x", "--format", "jsonl", "--out", "o"],
        vec!["emit", "--egress", "e", "--slab", "s", "--out", "o", "--out", "o"],
        vec!["emit", "--egress", "e", "--slab", "s", "--out", "o", "--mapping", "m"],
    ];
    for args in cases {
        let o = ingest(&args);
        assert_eq!((o.code, o.stop["code"].as_str().unwrap()), (64, "NC-E-USAGE"), "{args:?}");
    }
}

/// Runs `nc-rust run` with the fraud chain over `ingress` in `dir`.
fn nc_rust_run(dir: &Path, ingress: &Path, slots: u64) -> i32 {
    let args: Vec<String> = [
        "run",
        "--in",
        p(ingress),
        "--out",
        p(&dir.join("egress.bin")),
        "--dlq",
        p(&dir.join("dlq.bin")),
        "--savepoint",
        p(&dir.join("sp")),
        "--profile",
        "account",
        "--layout",
        "fraud_auth",
        "--slots",
        &slots.to_string(),
        "--operators",
        "fraud.spend,fraud.velocity,fraud.geo",
        "--partition",
        "3",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    nc_cli::main_with_args(&args)
}

fn emit_files(dir: &Path, extra: &[&str]) -> Out {
    let (eg, sl, al, un) = (p(&dir.join("egress.bin")).to_owned(), p(&dir.join("slab.bin")).to_owned(), p(&dir.join("alerts.jsonl")).to_owned(), p(&dir.join("unclaimed.jsonl")).to_owned());
    let mut args = vec!["emit", "--egress", eg.as_str(), "--slab", sl.as_str(), "--out", al.as_str(), "--unclaimed", un.as_str()];
    args.extend_from_slice(extra);
    ingest(&args)
}

// @spec NC-INGRESS-DET-002
#[test]
fn zero_etl_round_trip() {
    let dir = scratch("cli-roundtrip");
    let t = transcode(&dir, &[]);
    assert_eq!(t.out.code, 0, "{}", t.out.stop_text);
    assert_eq!(nc_rust_run(&dir, &dir.join("ingress.bin"), 1_000_000), 0);
    let o = emit_files(&dir, &[]);
    assert_eq!(o.code, 0, "{}", o.stop_text);
    // The accepted lines, in sequence order.
    let src = read(&fixture("auth.jsonl"));
    let lines: Vec<&[u8]> = src.split(|&b| b == b'\n').filter(|l| !l.is_empty()).collect();
    let rejected: Vec<usize> = read_str(&dir.join("rejects.jsonl")).lines().map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap()["source_index"].as_u64().unwrap() as usize).collect();
    assert_eq!(rejected, vec![5, 7, 10]);
    let accepted: Vec<&[u8]> = lines.iter().enumerate().filter(|(i, _)| !rejected.contains(i)).map(|(_, l)| *l).collect();
    let alerts = read(&dir.join("alerts.jsonl"));
    let alert_lines: Vec<&[u8]> = alerts.split_inclusive(|&b| b == b'\n').collect();
    let mut alerted = Vec::new();
    for a in &alert_lines {
        let v: serde_json::Value = serde_json::from_slice(a).unwrap();
        let seq = v["nanocrick"]["sequence_id"].as_u64().unwrap() as usize;
        let orig = accepted[seq];
        let end = orig.iter().rposition(|&b| b == b'}').unwrap();
        let mut prefix = orig[..end].to_vec();
        prefix.extend_from_slice(b",\"nanocrick\":");
        assert!(a.starts_with(&prefix), "alert of line {seq} does not start with its original bytes");
        alerted.push(v["event_id"].as_str().unwrap().to_string());
    }
    assert_eq!(alerted, ["e-000003", "e-000005", "e-000010", "e-000015", "e-000020"]);
    assert_eq!(o.stop["alerts_out"], 5);
    assert_eq!(o.stop["unclaimed"], 0);
}

// @spec NC-INGRESS-DET-001
#[test]
fn outputs_are_identical_across_runs() {
    let mut outs = Vec::new();
    for i in 0..2 {
        let dir = scratch("cli-det");
        let mapping = p(&fixture("mapping.yaml")).to_owned();
        let input = p(&fixture("auth.jsonl")).to_owned();
        // Different working directories and environments.
        let mut cmd = Command::new(BIN);
        cmd.args(["transcode", "--mapping", &mapping, "--in", &input, "--format", "jsonl", "--out", "ingress.bin", "--slab", "slab.bin", "--interner", "interner.bin", "--rejects", "rejects.jsonl", "--barrier-bytes", "700"]);
        cmd.current_dir(&dir).env("TZ", if i == 0 { "UTC" } else { "Asia/Tokyo" }).env("NC_RANDOM", format!("{i}")).stderr(Stdio::null());
        assert!(cmd.status().unwrap().success());
        assert_eq!(nc_rust_run(&dir, &dir.join("ingress.bin"), 1_000_000), 0);
        assert_eq!(emit_files(&dir, &[]).code, 0);
        let files: Vec<Vec<u8>> = ["ingress.bin", "slab.bin", "interner.bin", "rejects.jsonl", "alerts.jsonl", "unclaimed.jsonl"].iter().map(|f| read(&dir.join(f))).collect();
        assert!(files.iter().all(|f| !f.is_empty()) || files[5].is_empty());
        outs.push(files);
    }
    assert_eq!(outs[0], outs[1]);
}

const SMALL: &str = "layout: fraud_auth\nslot_count: 64\ncoat_check: true\nfields:\n  timestamp_ns: { from: ts, timestamp: rfc3339 }\n  domain_id: { from: account_uuid, intern: dense }\n  category_code: { from: mcc, as: u16 }\n  primary_value: { from: amount_cents, as: i64 }\n  secondary_value: { from: merchant.name, hash: xxh64 }\n";

/// Transcodes the fixture with 64 slots and a barrier every 5 records, then runs the fraud
/// chain with `slots` slots: the savepoint pair `sp.a` / `sp.b` holds the last epochs.
fn with_savepoint(name: &str, slots: u64) -> PathBuf {
    let dir = scratch(name);
    let m = write(&dir, "m.yaml", SMALL);
    let o = |n: &str| p(&dir.join(n)).to_owned();
    let (a, b, c, i) = (o("ingress.bin"), o("slab.bin"), o("rejects.jsonl"), o("interner.bin"));
    let inp = p(&fixture("auth.jsonl")).to_owned();
    let out = ingest(&["transcode", "--mapping", p(&m), "--in", &inp, "--format", "jsonl", "--out", &a, "--slab", &b, "--rejects", &c, "--interner", &i, "--barrier-every", "5"]);
    assert_eq!(out.code, 0, "{}", out.stop_text);
    assert_eq!(nc_rust_run(&dir, &dir.join("ingress.bin"), slots), 0);
    dir
}

fn latest_image(dir: &Path) -> Vec<u8> {
    let imgs: Vec<Vec<u8>> = ["sp.a", "sp.b"].iter().map(|f| read(&dir.join(f))).filter(|b| !b.is_empty()).collect();
    imgs.into_iter().max_by_key(|b| u64::from_le_bytes(b[32..40].try_into().unwrap())).unwrap()
}

// @spec NC-INGRESS-EGRESS-007
#[test]
fn emit_with_a_savepoint_adds_epoch_and_risk_flags() {
    let dir = with_savepoint("cli-sp", 64);
    let o = emit_files(&dir, &["--savepoint", p(&dir.join("sp")).to_owned().leak()]);
    assert_eq!(o.code, 0, "{}", o.stop_text);
    let img = latest_image(&dir);
    let epoch = u64::from_le_bytes(img[32..40].try_into().unwrap());
    assert!(epoch >= 2);
    let alerts = read_str(&dir.join("alerts.jsonl"));
    assert_eq!(alerts.lines().count(), 5);
    for l in alerts.lines() {
        let v: serde_json::Value = serde_json::from_str(l).unwrap();
        let n = &v["nanocrick"];
        let d = n["domain_id"].as_u64().unwrap() as usize;
        let at = 4096 + d * 64 + 32;
        let tail = format!(",\"epoch\":{epoch},\"risk_flags\":[{},{},{}]}}}}", img[at], img[at + 1], img[at + 2]);
        assert!(l.ends_with(&tail), "{l}");
        assert!(n["risk_flags"].as_array().unwrap().iter().any(|f| f == 1));
    }
    // Validation only reads: the savepoint files are unchanged and no .tmp was made.
    let before = (read(&dir.join("sp.a")), read(&dir.join("sp.b")));
    emit_files(&dir, &["--savepoint", p(&dir.join("sp")).to_owned().leak()]);
    assert_eq!(before, (read(&dir.join("sp.a")), read(&dir.join("sp.b"))));
    assert!(!dir.join("sp.a.tmp").exists() && !dir.join("sp.b.tmp").exists());
}

// @spec NC-INGRESS-EGRESS-008
#[test]
fn a_domain_beyond_the_savepoint_slots_is_unclaimed() {
    let big = with_savepoint("cli-sp-big", 64);
    let small = with_savepoint("cli-sp-small", 2);
    // The egress of the 64-slot run against the 2-slot savepoint.
    let o = emit_files(&big, &["--savepoint", p(&small.join("sp")).to_owned().leak()]);
    assert_eq!(o.code, 0, "{}", o.stop_text);
    let unclaimed = read_str(&big.join("unclaimed.jsonl"));
    let out_of_range: Vec<serde_json::Value> = unclaimed.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert!(!out_of_range.is_empty());
    for u in &out_of_range {
        assert_eq!(u["reason"], "domain_out_of_range");
        assert!(u["domain_id"].as_u64().unwrap() >= 2);
    }
    let claimed = read_str(&big.join("alerts.jsonl"));
    for l in claimed.lines() {
        let v: serde_json::Value = serde_json::from_str(l).unwrap();
        assert!(v["nanocrick"]["domain_id"].as_u64().unwrap() < 2);
    }
}

fn patch_header(path: &Path, f: impl FnOnce(&mut [u8])) {
    let mut b = read(path);
    f(&mut b);
    let crc = crc32fast::hash(&b[..124]);
    b[124..128].copy_from_slice(&crc.to_le_bytes());
    std::fs::write(path, b).unwrap();
}

// @spec NC-INGRESS-EGRESS-009
#[test]
fn a_savepoint_without_risk_flags_exits_78() {
    let dir = with_savepoint("cli-sp-profile", 64);
    for f in ["sp.a", "sp.b"] {
        if dir.join(f).exists() {
            patch_header(&dir.join(f), |b| b[14..16].copy_from_slice(&2u16.to_le_bytes()));
        }
    }
    assert!(nc_core::savepoint::verify(&dir.join("sp.a")).is_ok(), "still a valid image");
    let o = emit_files(&dir, &["--savepoint", p(&dir.join("sp")).to_owned().leak()]);
    assert_eq!((o.code, o.stop["code"].as_str().unwrap()), (78, "NC-E-SAVEPOINT-CONFIG"));
    assert!(!dir.join("alerts.jsonl").exists() && !dir.join("alerts.jsonl.tmp").exists());
    // Profile 3 (ACCOUNT_WINDOWED) is accepted.
    for f in ["sp.a", "sp.b"] {
        if dir.join(f).exists() {
            patch_header(&dir.join(f), |b| b[14..16].copy_from_slice(&3u16.to_le_bytes()));
        }
    }
    assert_eq!(emit_files(&dir, &["--savepoint", p(&dir.join("sp")).to_owned().leak()]).code, 0);
}

// @spec NC-INGRESS-EGRESS-011
#[test]
fn a_savepoint_with_no_valid_image_exits_65() {
    let dir = with_savepoint("cli-sp-invalid", 64);
    // One file invalid: the other is used.
    let mut b = read(&dir.join("sp.a"));
    let last = b.len() - 4096 - 1;
    b[4096] ^= 0xFF;
    std::fs::write(dir.join("sp.a"), &b).unwrap();
    assert_eq!(emit_files(&dir, &["--savepoint", p(&dir.join("sp")).to_owned().leak()]).code, 0);
    std::fs::remove_file(dir.join("alerts.jsonl")).unwrap();
    std::fs::remove_file(dir.join("unclaimed.jsonl")).unwrap();
    let mut b = read(&dir.join("sp.b"));
    b[last] ^= 0xFF;
    b[4096] ^= 0x0F;
    std::fs::write(dir.join("sp.b"), &b).unwrap();
    let o = emit_files(&dir, &["--savepoint", p(&dir.join("sp")).to_owned().leak()]);
    assert_eq!((o.code, o.stop["code"].as_str().unwrap()), (65, "NC-E-SAVEPOINT-INVALID"));
    assert!(!dir.join("alerts.jsonl").exists() && !dir.join("unclaimed.jsonl").exists());
}

// @spec NC-INGRESS-EGRESS-010
#[test]
fn emit_of_a_truncated_egress_exits_65() {
    let dir = scratch("cli-trunc");
    let t = transcode(&dir, &[]);
    assert_eq!(t.out.code, 0);
    let mut b = read(&dir.join("ingress.bin"));
    b.truncate(b.len() - 1);
    std::fs::write(dir.join("egress.bin"), b).unwrap();
    let o = emit_files(&dir, &[]);
    assert_eq!((o.code, o.stop["code"].as_str().unwrap()), (65, "NC-E-INPUT-TRUNCATED"));
    assert!(!dir.join("alerts.jsonl").exists());
}
