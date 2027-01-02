//! H-1 inside a pipeline (break hunt of 2027-01-01): one JSONL line with `HUNT_DEPTH` nested
//! brackets, read by `JsonlSource` as the source of a `Pipeline` with partition `HUNT_PART`
//! (`3` or `1,1,1`). Copy to `crates/nanocrick-ingress/tests/hunt_deep.rs`; run the test binary
//! under `prlimit --core=1:1` (a stack overflow aborts the process).
mod common;
use common::*;
use nc_ingress::{IngressConfig, JsonlInput, JsonlSource, Mapping};

const PM: &str = "layout: fraud_auth\nslot_count: 8\nfields:\n  sequence_id: { sequence: auto }\n  timestamp_ns: { from: t, timestamp: epoch_s }\n  domain_id: { from: d, as: u32 }\n  primary_value: { from: p }\n";

#[test]
fn a_deep_line_through_a_pipeline() {
    use nc_core::pipeline::{FileSink, Pipeline};
    let depth: usize = std::env::var("HUNT_DEPTH").ok().and_then(|s| s.parse().ok()).unwrap_or(100);
    let part: Vec<usize> = std::env::var("HUNT_PART").unwrap_or_else(|_| "3".into()).split(',').map(|s| s.parse().unwrap()).collect();
    let dir = scratch("deep");
    let mut s = String::from("{\"t\":1000,\"d\":1,\"p\":5}\n");
    s.push_str(&format!("{{\"t\":1001,\"d\":2,\"p\":6,\"x\":{}{}}}\n", "[".repeat(depth), "]".repeat(depth)));
    s.push_str("{\"t\":1002,\"d\":3,\"p\":7}\n");
    let input = write(&dir, "in.jsonl", s);
    let cfg = IngressConfig { slab: None, interner: None, rejects: Some(dir.join("rejects.jsonl")), barrier_every: Some(1), barrier_bytes: None };
    let src = JsonlSource::open(Mapping::from_yaml(PM).unwrap(), JsonlInput::File(input), cfg).unwrap();
    let r = Pipeline::builder()
        .source(src)
        .sink(FileSink::open_lazy(&dir.join("egress.bin")).unwrap())
        .dlq(FileSink::open_lazy(&dir.join("dlq.bin")).unwrap())
        .savepoint(dir.join("sp"))
        .operators(vec![nc_cli::fraud::spend(), nc_cli::fraud::velocity(), nc_cli::fraud::geo()])
        .partition(&part)
        .profile(1)
        .layout(1)
        .slot_count(8)
        .build()
        .unwrap()
        .run();
    match r {
        Ok(r) => println!("depth {depth} partition {part:?}: ok, records_in {} epochs {} rejects {:?}", r.records_in, r.epochs_committed, read_str(&dir.join("rejects.jsonl"))),
        Err(e) => println!("depth {depth} partition {part:?}: error {} {}", e.code, e.detail),
    }
}
