//! Break hunt of 2027-01-01: writes the small Parquet files that `h8/repro.sh` damages.
//! Not part of the repository: copy to `crates/nanocrick-ingress/tests/hunt_pq.rs` of a clone and
//! run `HUNT_PQ_OUT=DIR cargo test -p nanocrick-ingress --test hunt_pq`.
use parquet::basic::Compression;
use parquet::data_type::{BoolType, DoubleType, Int32Type, Int64Type};
use parquet::file::properties::WriterProperties;
use parquet::file::writer::SerializedFileWriter;
use parquet::schema::parser::parse_message_type;
use std::sync::Arc;

#[test]
fn write_files() {
    let Some(dir) = std::env::var_os("HUNT_PQ_OUT") else { return };
    let dir = std::path::PathBuf::from(dir);
    let n = 100usize;
    // u: required unsigned 32-bit; k: required int64; b: required boolean; d: required double
    let schema = "message m { required int32 u (INTEGER(32,false)); required int64 k; required boolean b; required double d; }";
    let schema = Arc::new(parse_message_type(schema).unwrap());
    let props = Arc::new(WriterProperties::builder().set_compression(Compression::UNCOMPRESSED).set_dictionary_enabled(false).set_statistics_enabled(parquet::file::properties::EnabledStatistics::None).build());
    let f = std::fs::File::create(dir.join("rows100.parquet")).unwrap();
    let mut w = SerializedFileWriter::new(f, schema, props).unwrap();
    let mut rg = w.next_row_group().unwrap();
    let mut i = 0;
    while let Some(mut col) = rg.next_column().unwrap() {
        match i {
            0 => col.typed::<Int32Type>().write_batch(&(0..n as i32).map(|x| x + 1).collect::<Vec<_>>(), None, None),
            1 => col.typed::<Int64Type>().write_batch(&(0..n as i64).map(|x| 1000 + x).collect::<Vec<_>>(), None, None),
            2 => col.typed::<BoolType>().write_batch(&(0..n).map(|x| x % 2 == 0).collect::<Vec<_>>(), None, None),
            _ => col.typed::<DoubleType>().write_batch(&(0..n).map(|x| x as f64).collect::<Vec<_>>(), None, None),
        }
        .unwrap();
        col.close().unwrap();
        i += 1;
    }
    rg.close().unwrap();
    w.close().unwrap();
    // One required int64 column only: no column that is read with an index that can be out of bounds.
    let schema = Arc::new(parse_message_type("message m { required int64 k; }").unwrap());
    let props = Arc::new(WriterProperties::builder().set_compression(Compression::UNCOMPRESSED).set_dictionary_enabled(false).set_statistics_enabled(parquet::file::properties::EnabledStatistics::None).build());
    let f = std::fs::File::create(dir.join("k100.parquet")).unwrap();
    let mut w = SerializedFileWriter::new(f, schema, props).unwrap();
    let mut rg = w.next_row_group().unwrap();
    while let Some(mut col) = rg.next_column().unwrap() {
        col.typed::<Int64Type>().write_batch(&(0..n as i64).map(|x| 1000 + x).collect::<Vec<_>>(), None, None).unwrap();
        col.close().unwrap();
    }
    rg.close().unwrap();
    w.close().unwrap();
}
