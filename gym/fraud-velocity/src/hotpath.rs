//! In-memory hot path (fraud-velocity-design §1.2): the pipeline over records held in memory with
//! counting sinks and no barrier, so a run reads no file, writes no file and commits nothing. The
//! cells run in this process.
use crate::clock::raw_ns;
use nc_abi::{status, WireRecord};
use nc_core::pipeline::{Pipeline, RunReport, Sink, Source};
use nc_core::NcError;
use std::path::Path;
use std::sync::Arc;

/// The chains of the in-memory cells.
pub const FRAUD: &str = "fraud";
/// The application chain (`tally.count,tally.limit`, conformance-design §3.4).
pub const TALLY: &str = "tally";

/// One in-memory cell: (chain, stream, runtime, partition).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HotCell {
    pub chain: &'static str,
    /// `uniform` or `zipf` for the fraud chain, `a1x` for the tally chain.
    pub stream: &'static str,
    pub runtime: &'static str,
    pub partition: &'static str,
}

/// The cells, in report order: the fraud chain over both distributions in `nc-rust` (native and
/// c-ffi), then the tally chain in `nc-rust` (native and c-ffi).
pub fn hot_cells(dists: &[&'static str]) -> Vec<HotCell> {
    let mut v = Vec::new();
    for &stream in dists {
        for runtime in ["nc-rust-native", "nc-rust-c-ffi"] {
            for partition in crate::PARTITIONS {
                v.push(HotCell { chain: FRAUD, stream, runtime, partition });
            }
        }
    }
    for runtime in ["nc-rust-native", "nc-rust-c-ffi"] {
        for partition in ["2", "1,1"] {
            v.push(HotCell { chain: TALLY, stream: "a1x", runtime, partition });
        }
    }
    v
}

/// Serves records from memory.
struct MemSource {
    recs: Arc<Vec<WireRecord>>,
    pos: usize,
}

impl Source for MemSource {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        let n = buf.len().min(self.recs.len() - self.pos);
        buf[..n].copy_from_slice(&self.recs[self.pos..self.pos + n]);
        self.pos += n;
        Ok(n)
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        self.pos = record_index as usize;
        Ok(())
    }
    fn len_records(&self) -> Option<u64> {
        Some(self.recs.len() as u64)
    }
}

/// Counts records without keeping them.
struct CountSink(u64);

impl Sink for CountSink {
    fn push(&mut self, recs: &[WireRecord]) -> Result<(), NcError> {
        self.0 += recs.len() as u64;
        Ok(())
    }
    fn sync(&mut self) -> Result<u64, NcError> {
        Ok(self.0)
    }
    fn truncate(&mut self, record_count: u64) -> Result<(), NcError> {
        self.0 = record_count;
        Ok(())
    }
    fn len_records(&self) -> Result<u64, NcError> {
        Ok(self.0)
    }
}

/// The fraud stream of the end-to-end fixture (`records` positions, `slots` slots, `G1` seed,
/// `poison_every = 997`, CRC on) without its CHECKPOINT records, ending with END_OF_STREAM.
pub fn fraud_stream(dist: &str, records: u64, slots: u64) -> Vec<WireRecord> {
    let cfg = nc_datagen::Config {
        seed: nc_datagen::GOLDEN_SEED,
        record_count: records,
        slot_count: slots,
        barrier_every: u64::MAX,
        poison_every: 997,
        dist: if dist == "zipf" { nc_datagen::Dist::Zipf } else { nc_datagen::Dist::Uniform },
        zipf_contiguous: false,
        crc: true,
    };
    let mut v = Vec::with_capacity(records as usize + 1);
    nc_datagen::generate_each(&cfg, |r| {
        if r.status_flag != status::CHECKPOINT {
            v.push(*r);
        }
        Ok::<(), std::convert::Infallible>(())
    })
    .unwrap_or_else(|e| match e {});
    v
}

/// The tally stream: the records of `A1` other than its CHECKPOINTs and END_OF_STREAM, repeated
/// until at least `records` are queued, then END_OF_STREAM; it runs over `A1_SLOTS` slots.
pub fn tally_stream(records: u64) -> Vec<WireRecord> {
    let a1 = nc_datagen::a1();
    let body: Vec<WireRecord> = a1.iter().copied().filter(|r| !nc_core::validate::is_control(r.status_flag)).collect();
    let eos = *a1.last().expect("A1 ends with END_OF_STREAM");
    let mut v = Vec::with_capacity(records as usize + body.len() + 1);
    while (v.len() as u64) < records {
        v.extend_from_slice(&body);
    }
    v.push(eos);
    v
}

/// One timed in-process run: (monotonic-raw nanoseconds, report).
pub fn run_rust(cell: &HotCell, recs: &Arc<Vec<WireRecord>>, slots: u64, scratch: &Path) -> Result<(u64, RunReport), String> {
    let c_ffi = cell.runtime == "nc-rust-c-ffi";
    let (names, layout, profile): (&[&str], u8, u16) = if cell.chain == TALLY {
        (&["tally.count", "tally.limit"], nc_datagen::A1_LAYOUT, 0x8000)
    } else {
        (&["fraud.spend", "fraud.velocity", "fraud.geo"], nc_abi::layout::FRAUD_AUTH, nc_abi::profile::ACCOUNT)
    };
    let ops = names.iter().map(|n| nc_cli::operator_by_name(n, c_ffi).ok_or_else(|| format!("no operator {n}"))).collect::<Result<Vec<_>, _>>()?;
    let partition: Vec<usize> = cell.partition.split(',').map(|x| x.parse().unwrap()).collect();
    let _ = std::fs::remove_dir_all(scratch);
    std::fs::create_dir_all(scratch).map_err(|e| e.to_string())?;
    let p = Pipeline::builder()
        .source(MemSource { recs: recs.clone(), pos: 0 })
        .sink(CountSink(0))
        .dlq(CountSink(0))
        .savepoint(scratch.join("sp"))
        .operators(ops)
        .partition(&partition)
        .layout(layout)
        .profile(profile)
        .slot_count(slots)
        .build()
        .map_err(|e| e.to_string())?;
    let t = raw_ns();
    let rep = p.run().map_err(|e| e.to_string())?;
    Ok((raw_ns() - t, rep))
}

/// A report's counters: records in, out, DLQ, dropped, control.
pub fn counters(r: &RunReport) -> [u64; 5] {
    [r.records_in, r.records_out, r.records_dlq, r.records_dropped, r.records_control]
}
