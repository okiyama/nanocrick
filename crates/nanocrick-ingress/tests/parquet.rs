//! Parquet adapter (`ingress-design.md` §3.3).
mod common;
use common::*;
use nc_core::pipeline::Source;
use nc_ingress::{IngressConfig, Mapping, ParquetSource};
use parquet::basic::Compression;
use parquet::data_type::{BoolType, ByteArray, ByteArrayType, DoubleType, FixedLenByteArray, FixedLenByteArrayType, FloatType, Int32Type, Int64Type, Int96, Int96Type};
use parquet::file::properties::WriterProperties;
use parquet::file::writer::SerializedFileWriter;
use parquet::schema::parser::parse_message_type;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Clone)]
enum V {
    Bool(Vec<bool>),
    I32(Vec<i32>),
    I64(Vec<i64>),
    F32(Vec<f32>),
    F64(Vec<f64>),
    Bytes(Vec<Vec<u8>>),
    Fixed(Vec<Vec<u8>>),
    I96(Vec<[u32; 3]>),
}

/// One leaf column's values (present ones only) and levels.
#[derive(Clone)]
struct C(V, Option<Vec<i16>>, Option<Vec<i16>>);

fn c(v: V) -> C {
    C(v, None, None)
}
fn cd(v: V, d: &[i16]) -> C {
    C(v, Some(d.to_vec()), None)
}
fn cdr(v: V, d: &[i16], r: &[i16]) -> C {
    C(v, Some(d.to_vec()), Some(r.to_vec()))
}

fn write_parquet(path: &Path, schema: &str, codec: Compression, groups: &[Vec<C>]) {
    let schema = Arc::new(parse_message_type(schema).unwrap());
    let props = Arc::new(WriterProperties::builder().set_compression(codec).build());
    let f = std::fs::File::create(path).unwrap();
    let mut w = SerializedFileWriter::new(f, schema, props).unwrap();
    for g in groups {
        let mut rg = w.next_row_group().unwrap();
        let mut cols = g.iter();
        while let Some(mut col) = rg.next_column().unwrap() {
            let C(v, d, r) = cols.next().expect("a column per leaf").clone();
            let (d, r) = (d.as_deref(), r.as_deref());
            match v {
                V::Bool(x) => col.typed::<BoolType>().write_batch(&x, d, r),
                V::I32(x) => col.typed::<Int32Type>().write_batch(&x, d, r),
                V::I64(x) => col.typed::<Int64Type>().write_batch(&x, d, r),
                V::F32(x) => col.typed::<FloatType>().write_batch(&x, d, r),
                V::F64(x) => col.typed::<DoubleType>().write_batch(&x, d, r),
                V::Bytes(x) => col.typed::<ByteArrayType>().write_batch(&x.into_iter().map(ByteArray::from).collect::<Vec<_>>(), d, r),
                V::Fixed(x) => col.typed::<FixedLenByteArrayType>().write_batch(&x.into_iter().map(|b| FixedLenByteArray::from(ByteArray::from(b))).collect::<Vec<_>>(), d, r),
                V::I96(x) => col.typed::<Int96Type>().write_batch(
                    &x.into_iter()
                        .map(|a| {
                            let mut i = Int96::new();
                            i.set_data(a[0], a[1], a[2]);
                            i
                        })
                        .collect::<Vec<_>>(),
                    d,
                    r,
                ),
            }
            .unwrap();
            col.close().unwrap();
        }
        rg.close().unwrap();
    }
    w.close().unwrap();
}

fn s(x: &str) -> Vec<u8> {
    x.as_bytes().to_vec()
}

const ALL_TYPES: &str = "message m {
  required int64 id;
  optional binary name (STRING);
  optional binary e (ENUM);
  optional binary j (JSON);
  optional fixed_len_byte_array(16) u (UUID);
  optional int32 small (INTEGER(8,false));
  optional int64 big (INTEGER(64,false));
  optional int32 si (INTEGER(16,true));
  optional int32 dec32 (DECIMAL(9,2));
  optional int64 dec64 (DECIMAL(18,0));
  optional fixed_len_byte_array(4) decf (DECIMAL(9,3));
  optional binary decb (DECIMAL(20,1));
  optional int32 d (DATE);
  optional int32 tm (TIME(MILLIS,true));
  optional int64 ts (TIMESTAMP(NANOS,true));
  optional boolean b;
  optional int32 i32;
  optional float f;
  optional double g;
  optional binary raw;
  optional fixed_len_byte_array(3) fx;
  optional group merchant {
    required binary name (STRING);
    optional int32 zip;
  }
  optional group tags (LIST) {
    repeated group list {
      optional binary element (STRING);
    }
  }
}";

/// Two rows: everything present; everything null (and an empty list in a third row).
fn all_types_file(dir: &Path) -> PathBuf {
    let p = dir.join("all.parquet");
    let uuid: Vec<u8> = (0u8..16).map(|i| i * 17).collect();
    let present = [1i16, 0, 0];
    write_parquet(
        &p,
        ALL_TYPES,
        Compression::SNAPPY,
        &[vec![
            c(V::I64(vec![1, 2, 3])),
            cd(V::Bytes(vec![s("Ünïcode \"q\"\n")]), &present),
            cd(V::Bytes(vec![s("RED")]), &present),
            cd(V::Bytes(vec![s("{\"k\":1}")]), &present),
            cd(V::Fixed(vec![uuid]), &present),
            cd(V::I32(vec![-1]), &present),
            cd(V::I64(vec![-1]), &present),
            cd(V::I32(vec![-300]), &present),
            cd(V::I32(vec![-1234]), &present),
            cd(V::I64(vec![42]), &present),
            cd(V::Fixed(vec![(-5i32).to_be_bytes().to_vec()]), &present),
            cd(V::Bytes(vec![vec![0x01, 0x00]]), &present),
            cd(V::I32(vec![20_000]), &present),
            cd(V::I32(vec![3_600_000]), &present),
            cd(V::I64(vec![1_793_956_502_250_000_000]), &present),
            cd(V::Bool(vec![true]), &present),
            cd(V::I32(vec![-7]), &present),
            cd(V::F32(vec![0.1]), &present),
            cd(V::F64(vec![2.0]), &present),
            cd(V::Bytes(vec![vec![0xDE, 0xAD]]), &present),
            cd(V::Fixed(vec![vec![0, 1, 0xFF]]), &present),
            // merchant.name (required inside optional group): def 1 present, 0 null group.
            cd(V::Bytes(vec![s("Corner Grocer")]), &[1, 0, 0]),
            cd(V::I32(vec![]), &[1, 0, 0]),
            // tags: row 0 ["a", null, "b"]; row 1 null; row 2 [].
            cdr(V::Bytes(vec![s("a"), s("b")]), &[3, 2, 3, 0, 1], &[0, 1, 1, 0, 0]),
        ]],
    );
    p
}

const WANT_ROW0: &str = concat!(
    "{\"id\":1,\"name\":\"Ünïcode \\\"q\\\"\\n\",\"e\":\"RED\",\"j\":\"{\\\"k\\\":1}\",\"u\":\"00112233-4455-6677-8899-aabbccddeeff\",",
    "\"small\":4294967295,\"big\":18446744073709551615,\"si\":-300,\"dec32\":\"-12.34\",\"dec64\":\"42\",\"decf\":\"-0.005\",\"decb\":\"25.6\",",
    "\"d\":20000,\"tm\":3600000,\"ts\":1793956502250000000,\"b\":true,\"i32\":-7,\"f\":0.1,\"g\":2.0,\"raw\":\"dead\",\"fx\":\"0001ff\",",
    "\"merchant\":{\"name\":\"Corner Grocer\",\"zip\":null},\"tags\":[\"a\",null,\"b\"]}"
);
const WANT_ROW1: &str = concat!(
    "{\"id\":2,\"name\":null,\"e\":null,\"j\":null,\"u\":null,\"small\":null,\"big\":null,\"si\":null,\"dec32\":null,\"dec64\":null,",
    "\"decf\":null,\"decb\":null,\"d\":null,\"tm\":null,\"ts\":null,\"b\":null,\"i32\":null,\"f\":null,\"g\":null,\"raw\":null,\"fx\":null,",
    "\"merchant\":null,\"tags\":null}"
);

fn open(m: &str, p: &Path, dir: &Path, tweak: impl FnOnce(&mut IngressConfig)) -> ParquetSource {
    let m = Mapping::from_yaml(m).unwrap();
    let mut cfg = IngressConfig {
        slab: m.coat_check().then(|| dir.join("slab.bin")),
        interner: m.interns().then(|| dir.join("interner.bin")),
        rejects: Some(dir.join("rejects.jsonl")),
        ..Default::default()
    };
    tweak(&mut cfg);
    let mut src = ParquetSource::open(m, p, cfg).unwrap();
    src.seek(0).unwrap();
    src.restore_sidecar(0).unwrap();
    src
}

// @spec NC-INGRESS-SRC-006, NC-INGRESS-SRC-012, NC-INGRESS-SRC-013, NC-INGRESS-COAT-002
#[test]
fn rows_become_canonical_json() {
    let dir = scratch("pq-all");
    let p = all_types_file(&dir);
    let m = "layout: 1\ncoat_check: true\nfields:\n  category_code: { from: small, as: u16 }\n  secondary_value: { from: merchant.name, hash: xxh64 }\n  primary_value: { from: id }\n";
    let mut src = open(m, &p, &dir, |_| {});
    let recs = drain(&mut src, 16);
    // Row 0 fails category_code (4294967295 into u16); rows 1 and 2 have no merchant.
    let rejects = read_str(&dir.join("rejects.jsonl"));
    assert_eq!(rejects, "{\"source_index\":0,\"reason\":\"out_of_range\",\"target\":\"category_code\"}\n{\"source_index\":1,\"reason\":\"missing_field\",\"target\":\"category_code\"}\n{\"source_index\":2,\"reason\":\"missing_field\",\"target\":\"category_code\"}\n");
    assert!(data(&recs).is_empty());
    // A mapping every row passes coat-checks the canonical JSON.
    let dir = scratch("pq-all2");
    let p = all_types_file(&dir);
    let mut src = open("layout: 1\ncoat_check: true\nfields:\n  primary_value: { from: id }\n", &p, &dir, |_| {});
    let recs = data(&drain(&mut src, 16));
    assert_eq!(recs.len(), 3);
    let slab = read_str(&dir.join("slab.bin"));
    let row2 = WANT_ROW1.replace("\"id\":2", "\"id\":3").replace("\"tags\":null", "\"tags\":[]");
    assert_eq!(slab, format!("{WANT_ROW0}{WANT_ROW1}{row2}"));
    // The ticket points at each row's canonical JSON.
    let t = nc_ingress::CoatTicket::read(&recs[1]);
    assert_eq!((t.slab_offset, t.slab_len as usize), (WANT_ROW0.len() as u64, WANT_ROW1.len()));
    // Mapping paths read the canonical object: nested groups, unsigned annotations.
    let dir = scratch("pq-all3");
    let p = all_types_file(&dir);
    let m = "layout: 1\nfields:\n  secondary_value: { from: merchant.name, hash: xxh64 }\n  primary_value: { from: si }\n  timestamp_ns: { from: ts, timestamp: epoch_ns }\n  domain_id: { from: big, as: u32 }\n";
    let mut src = open(m, &p, &dir, |_| {});
    drain(&mut src, 16);
    assert!(read_str(&dir.join("rejects.jsonl")).starts_with("{\"source_index\":0,\"reason\":\"out_of_range\",\"target\":\"domain_id\"}\n"));
    let dir = scratch("pq-all4");
    let p = all_types_file(&dir);
    let m = "layout: 1\nfields:\n  secondary_value: { from: merchant.name, hash: xxh64 }\n  primary_value: { from: si }\n  timestamp_ns: { from: ts, timestamp: epoch_ns }\n";
    let mut src = open(m, &p, &dir, |_| {});
    let d = data(&drain(&mut src, 16));
    assert_eq!(d.len(), 1);
    assert_eq!((d[0].secondary_value, d[0].primary_value, d[0].timestamp_ns), (xxhash_rust::xxh64::xxh64(b"Corner Grocer", 0), -300, 1_793_956_502_250_000_000));
}

// @spec NC-INGRESS-SRC-012
#[test]
fn floats_are_shortest_round_trip_text() {
    let dir = scratch("pq-float");
    let p = dir.join("f.parquet");
    let f32s = [0.1f32, 1.0, -0.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 123.456, 16777216.0, 1.5e-7];
    let f64s = [0.1f64, 1.0, -0.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.1 + 0.2, 1e21, 5e-324];
    write_parquet(&p, "message m { required float f; required double g; }", Compression::UNCOMPRESSED, &[vec![c(V::F32(f32s.to_vec())), c(V::F64(f64s.to_vec()))]]);
    let mut src = open("layout: 1\ncoat_check: true\n", &p, &dir, |_| {});
    drain(&mut src, 16);
    let slab = read_str(&dir.join("slab.bin"));
    let rows: Vec<&str> = slab.split_inclusive('}').collect();
    let want_f = ["0.1", "1.0", "-0.0", "null", "null", "null", "123.456", "16777216.0", "1.5e-7"];
    let want_g = ["0.1", "1.0", "-0.0", "null", "null", "null", "0.30000000000000004", "1e+21", "5e-324"];
    // The exponent is spelled as serde_json writes it (`NC-INGRESS-COAT-002`).
    assert_eq!(serde_json::to_string(&1e21f64).unwrap(), want_g[7]);
    for i in 0..9 {
        assert_eq!(rows[i], format!("{{\"f\":{},\"g\":{}}}", want_f[i], want_g[i]), "row {i}");
        // Every number written round-trips to the same value.
        if want_f[i] != "null" {
            assert_eq!(want_f[i].parse::<f32>().unwrap().to_bits(), f32s[i].to_bits());
            assert_eq!(want_g[i].parse::<f64>().unwrap().to_bits(), f64s[i].to_bits());
        }
    }
}

// @spec NC-INGRESS-SRC-013
#[test]
fn decimals_on_every_physical_type() {
    let dir = scratch("pq-dec");
    let p = dir.join("d.parquet");
    let schema = "message m { required int32 a (DECIMAL(5,2)); required int64 b (DECIMAL(18,4)); required fixed_len_byte_array(16) c (DECIMAL(38,0)); required binary d (DECIMAL(30,3)); }";
    let big = i128::MAX.to_be_bytes().to_vec();
    let neg = (-1_234_567_890_123_456_789_012i128).to_be_bytes();
    write_parquet(
        &p,
        schema,
        Compression::GZIP(Default::default()),
        &[vec![
            c(V::I32(vec![-5, 12345, 0])),
            c(V::I64(vec![1, -987_654_321, 10_000])),
            c(V::Fixed(vec![big.clone(), neg.to_vec(), vec![0; 16]])),
            c(V::Bytes(vec![vec![0xFF], neg[6..].to_vec(), vec![]])),
        ]],
    );
    let mut src = open("layout: 1\ncoat_check: true\n", &p, &dir, |_| {});
    drain(&mut src, 16);
    let slab = read_str(&dir.join("slab.bin"));
    assert_eq!(
        slab,
        concat!(
            "{\"a\":\"-0.05\",\"b\":\"0.0001\",\"c\":\"170141183460469231731687303715884105727\",\"d\":\"-0.001\"}",
            "{\"a\":\"123.45\",\"b\":\"-98765.4321\",\"c\":\"-1234567890123456789012\",\"d\":\"-1234567890123456789.012\"}",
            "{\"a\":\"0.00\",\"b\":\"1.0000\",\"c\":\"0\",\"d\":\"0.000\"}"
        )
    );
}

// @spec NC-INGRESS-SRC-005
#[test]
fn row_groups_are_read_in_order_one_at_a_time() {
    let dir = scratch("pq-groups");
    let p = dir.join("g.parquet");
    let groups: Vec<Vec<C>> = (0..3).map(|g| vec![c(V::I32((0..4).map(|i| g * 4 + i).collect()))]).collect();
    write_parquet(&p, "message m { required int32 c; }", Compression::ZSTD(Default::default()), &groups);
    let mut src = open("layout: 1\nfields:\n  category_code: { from: c, as: u16 }\n", &p, &dir, |_| {});
    let mut buf = vec![zeroed(); 1];
    let mut codes = Vec::new();
    while src.pull(&mut buf).unwrap() == 1 {
        assert!(src.buffered_rows() <= 4, "at most one row group's rows are decoded");
        if buf[0].status_flag == nc_abi::status::NORMAL {
            codes.push(buf[0].category_code);
        }
    }
    assert_eq!(codes, (0..12).collect::<Vec<u16>>());
    assert_eq!(src.buffered_rows(), 0);
}

fn schema_error(schema: &str, cols: Vec<C>, codec: Compression, mapping: &str) -> nc_core::NcError {
    let dir = scratch("pq-bad");
    let p = dir.join("bad.parquet");
    write_parquet(&p, schema, codec, &[cols]);
    let out = dir.join("out");
    std::fs::create_dir(&out).unwrap();
    let m = Mapping::from_yaml(mapping).unwrap();
    let cfg = IngressConfig { slab: m.coat_check().then(|| out.join("slab.bin")), rejects: Some(out.join("rejects.jsonl")), ..Default::default() };
    let e = ParquetSource::open(m, &p, cfg).err().expect("open fails");
    assert_eq!(std::fs::read_dir(&out).unwrap().count(), 0, "no output file is written");
    e
}

// @spec NC-INGRESS-SRC-007
#[test]
fn unsupported_schemas_fail_at_open() {
    let cases: Vec<(&str, Vec<C>, Compression, &str)> = vec![
        (
            "message m { optional group mp (MAP) { repeated group key_value { required binary key (STRING); optional int32 value; } } }",
            vec![cdr(V::Bytes(vec![s("k")]), &[2], &[0]), cdr(V::I32(vec![]), &[2], &[0])],
            Compression::UNCOMPRESSED,
            "layout: 1\n",
        ),
        ("message m { required int96 t; }", vec![c(V::I96(vec![[1, 2, 3]]))], Compression::UNCOMPRESSED, "layout: 1\n"),
        ("message m { required fixed_len_byte_array(12) iv (INTERVAL); }", vec![c(V::Fixed(vec![vec![0; 12]]))], Compression::UNCOMPRESSED, "layout: 1\n"),
        ("message m { repeated int32 xs; }", vec![cdr(V::I32(vec![1, 2]), &[1, 1], &[0, 1])], Compression::UNCOMPRESSED, "layout: 1\n"),
        ("message m { required group g { repeated binary s (STRING); } }", vec![cdr(V::Bytes(vec![s("a")]), &[1], &[0])], Compression::UNCOMPRESSED, "layout: 1\n"),
        ("message m { required fixed_len_byte_array(2) h (FLOAT16); }", vec![c(V::Fixed(vec![vec![0, 0x3c]]))], Compression::UNCOMPRESSED, "layout: 1\n"),
        ("message m { required int32 c; }", vec![c(V::I32(vec![1]))], Compression::BROTLI(Default::default()), "layout: 1\n"),
        ("message m { required int32 c; }", vec![c(V::I32(vec![1]))], Compression::UNCOMPRESSED, "layout: 1\nfields:\n  category_code: { from: cc }\n"),
        ("message m { required group g { required int32 c; } }", vec![c(V::I32(vec![1]))], Compression::UNCOMPRESSED, "layout: 1\ncoat_check: true\npayload:\n  - { offset: 16, width: 4, from: c }\n"),
    ];
    for (i, (schema, cols, codec, m)) in cases.into_iter().enumerate() {
        let e = schema_error(schema, cols, codec, m);
        assert_eq!((e.code, e.exit_code), ("NC-E-INGEST-SCHEMA", 65), "case {i}: {e}");
    }
    // The codecs the build includes open.
    for codec in [Compression::UNCOMPRESSED, Compression::SNAPPY, Compression::GZIP(Default::default()), Compression::ZSTD(Default::default()), Compression::LZ4_RAW] {
        let dir = scratch("pq-codec");
        let p = dir.join("ok.parquet");
        write_parquet(&p, "message m { required int32 c; }", codec, &[vec![c(V::I32(vec![7]))]]);
        let mut src = open("layout: 1\nfields:\n  category_code: { from: c }\n", &p, &dir, |_| {});
        assert_eq!(data(&drain(&mut src, 4))[0].category_code, 7, "{codec:?}");
    }
}

// @spec NC-INGRESS-SRC-008
#[test]
fn invalid_utf8_in_any_string_column_rejects_the_row() {
    let dir = scratch("pq-utf8");
    let p = dir.join("u.parquet");
    write_parquet(
        &p,
        "message m { required int32 c; optional binary note (STRING); optional group g { optional binary e (ENUM); } }",
        Compression::UNCOMPRESSED,
        &[vec![c(V::I32(vec![1, 2, 3, 4])), cd(V::Bytes(vec![s("ok"), vec![0xFF, 0xFE]]), &[1, 1, 0, 0]), cd(V::Bytes(vec![vec![0xC3]]), &[2, 1, 0, 1])]],
    );
    let mut src = open("layout: 1\ncoat_check: true\nfields:\n  category_code: { from: c }\n", &p, &dir, |_| {});
    let d = data(&drain(&mut src, 8));
    assert_eq!(d.iter().map(|r| r.category_code).collect::<Vec<_>>(), vec![3, 4]);
    assert_eq!(
        read_str(&dir.join("rejects.jsonl")),
        "{\"source_index\":0,\"reason\":\"invalid_utf8\",\"target\":null}\n{\"source_index\":1,\"reason\":\"invalid_utf8\",\"target\":null}\n"
    );
    assert_eq!(read_str(&dir.join("slab.bin")), "{\"c\":3,\"note\":null,\"g\":null}{\"c\":4,\"note\":null,\"g\":{\"e\":null}}");
}

// @spec NC-INGRESS-BAR-002
#[test]
fn parquet_byte_budget_counts_canonical_json() {
    let dir = scratch("pq-bytes");
    let p = dir.join("b.parquet");
    // Canonical rows {"c":1} .. {"c":9}: 7 bytes each.
    write_parquet(&p, "message m { required int32 c; }", Compression::UNCOMPRESSED, &[vec![c(V::I32((1..=9).collect()))]]);
    let mut src = open("layout: 1\nfields:\n  category_code: { from: c, as: u16 }\n", &p, &dir, |c| c.barrier_bytes = Some(21));
    let kinds: String = drain(&mut src, 64).iter().map(|r| if r.status_flag == nc_abi::status::CHECKPOINT { 'C' } else { 'r' }).collect();
    assert_eq!(kinds, "rrrCrrrCrrrCr");
}

// @spec NC-INGRESS-SRC-009, NC-INGRESS-RST-001
#[test]
fn parquet_seek_and_len_records() {
    let dir = scratch("pq-seek");
    let p = dir.join("s.parquet");
    let groups: Vec<Vec<C>> = (0..3).map(|g| vec![c(V::I32((0..5).map(|i| g * 5 + i).collect()))]).collect();
    write_parquet(&p, "message m { required int32 c; }", Compression::SNAPPY, &groups);
    let m = "layout: 1\ncoat_check: true\nfields:\n  category_code: { from: c, as: u16 }\n";
    let mut src = open(m, &p, &dir, |c| c.barrier_every = Some(4));
    assert_eq!(Source::len_records(&src), None);
    let full = drain(&mut src, 64);
    for k in 0..=full.len() {
        let d = scratch("pq-seek-k");
        let mm = Mapping::from_yaml(m).unwrap();
        let mut s2 = ParquetSource::open(mm, &p, IngressConfig { slab: Some(d.join("slab.bin")), barrier_every: Some(4), ..Default::default() }).unwrap();
        let mut one = vec![zeroed(); 7];
        s2.pull(&mut one).unwrap();
        s2.seek(k as u64).unwrap();
        assert_eq!(bytes_of(&drain(&mut s2, 3)), bytes_of(&full[k..]), "seek({k})");
    }
}
