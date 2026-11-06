//! The runtime's sidecar-cursor obligation on the ingress adapters (runtime LLD §5).
mod common;
use common::*;
use nc_abi::status;
use nc_core::pipeline::Source;
use nc_ingress::{CoatTicket, IngressConfig, JsonlInput, JsonlSource, Mapping, ParquetSource};
use parquet::data_type::Int32Type;
use parquet::file::properties::WriterProperties;
use parquet::file::writer::SerializedFileWriter;
use std::path::Path;
use std::sync::Arc;

const M: &str = "layout: 1\ncoat_check: true\nfields:\n  category_code: { from: c, as: u16 }\n";

/// Pulls with `batch` until 0, checking that no record follows a CHECKPOINT within one pull and
/// that `sidecar_offset` after a pull ending in a CHECKPOINT covers exactly the records up to it.
fn check(src: &mut dyn Source, batch: usize) -> usize {
    let mut buf = vec![zeroed(); batch];
    let mut slab = 0u64;
    let mut checkpoints = 0;
    loop {
        let n = src.pull(&mut buf).unwrap();
        if n == 0 {
            return checkpoints;
        }
        for (i, r) in buf[..n].iter().enumerate() {
            if r.status_flag == status::CHECKPOINT {
                assert_eq!(i, n - 1, "a record follows a CHECKPOINT in the same pull (batch {batch})");
                checkpoints += 1;
            }
            if r.status_flag == status::NORMAL {
                slab += CoatTicket::read(r).slab_len as u64;
            }
        }
        if buf[n - 1].status_flag == status::CHECKPOINT {
            assert_eq!(src.sidecar_offset(), slab);
        }
    }
}

fn jsonl_input() -> Vec<u8> {
    let mut s = String::new();
    for i in 0..60 {
        s.push_str(&format!("{{\"c\":{}}}\n", i * 37 % 1000));
        if i % 7 == 0 {
            s.push_str("bad\n\n");
        }
    }
    s.into_bytes()
}

fn parquet_file(p: &Path) {
    let schema = Arc::new(parquet::schema::parser::parse_message_type("message m { required int32 c; }").unwrap());
    let mut w = SerializedFileWriter::new(std::fs::File::create(p).unwrap(), schema, Arc::new(WriterProperties::builder().build())).unwrap();
    for g in 0..4 {
        let mut rg = w.next_row_group().unwrap();
        let mut col = rg.next_column().unwrap().unwrap();
        col.typed::<Int32Type>().write_batch(&(0..15).map(|i| g * 100 + i).collect::<Vec<i32>>(), None, None).unwrap();
        col.close().unwrap();
        rg.close().unwrap();
    }
    w.close().unwrap();
}

// @spec NC-CORE-RT-074
#[test]
fn adapters_return_no_record_after_a_checkpoint_in_one_pull() {
    let dir = scratch("rt074");
    let input = write(&dir, "in.jsonl", jsonl_input());
    let pq = dir.join("in.parquet");
    parquet_file(&pq);
    let barriers: [(Option<u64>, Option<u64>); 3] = [(Some(1), None), (Some(4), None), (Some(3), Some(40))];
    for (every, bytes) in barriers {
        for batch in [1, 2, 3, 5, 8, 64, 4096] {
            let side = scratch("rt074-side");
            let cfg = IngressConfig { slab: Some(side.join("slab.bin")), barrier_every: every, barrier_bytes: bytes, ..Default::default() };
            let mut j = JsonlSource::open(Mapping::from_yaml(M).unwrap(), JsonlInput::File(input.clone()), cfg.clone()).unwrap();
            j.restore_sidecar(0).unwrap();
            assert!(check(&mut j, batch) > 0);
            let side = scratch("rt074-side");
            let cfg = IngressConfig { slab: Some(side.join("slab.bin")), ..cfg };
            let mut p = ParquetSource::open(Mapping::from_yaml(M).unwrap(), &pq, cfg).unwrap();
            p.restore_sidecar(0).unwrap();
            assert!(check(&mut p, batch) > 0);
        }
    }
}
