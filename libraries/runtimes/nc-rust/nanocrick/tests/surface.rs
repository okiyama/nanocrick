//! The facade's public surface: every documented path resolves, and a pipeline built only from
//! facade items runs end to end over in-memory sources and sinks.
use nanocrick::abi::{bytemuck, layout, profile, status, NC_ABI_VERSION};
use nanocrick::prelude::*;
use std::sync::{Arc, Mutex};

/// An in-memory source over a fixed list of records.
struct Records {
    recs: Vec<WireRecord>,
    pos: usize,
}

impl Source for Records {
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

/// An in-memory sink shared with the test.
#[derive(Clone, Default)]
struct Shared(Arc<Mutex<Vec<WireRecord>>>);

impl Sink for Shared {
    fn push(&mut self, recs: &[WireRecord]) -> Result<(), NcError> {
        self.0.lock().unwrap().extend_from_slice(recs);
        Ok(())
    }
    fn sync(&mut self) -> Result<u64, NcError> {
        Ok(self.0.lock().unwrap().len() as u64)
    }
    fn truncate(&mut self, record_count: u64) -> Result<(), NcError> {
        self.0.lock().unwrap().truncate(record_count as usize);
        Ok(())
    }
    fn len_records(&self) -> Result<u64, NcError> {
        Ok(self.0.lock().unwrap().len() as u64)
    }
}

/// Counts records per account in `tx_count` (slot bytes 8..15) and emits every record.
struct Count;

impl Operator for Count {
    fn info(&self) -> OpInfo {
        OpInfo {
            name: "surface.count",
            abi_version: NC_ABI_VERSION,
            layout_id: layout::FRAUD_AUTH,
            profile_id: profile::ACCOUNT,
            owned_slot_bytes: 0xFF00,
            owned_scratch_bytes: 0,
            algebra: Algebra::default(),
        }
    }
    fn apply(&mut self, _ctx: &OpCtx, _rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
        let a = slot.account();
        a.set_tx_count(a.tx_count() + 1);
        EMIT
    }
}

fn rec(seq: u64, status_flag: u8, domain_id: u32) -> WireRecord {
    let mut r: WireRecord = bytemuck::Zeroable::zeroed();
    r.sequence_id = seq;
    r.timestamp_ns = seq;
    r.status_flag = status_flag;
    if status_flag == status::NORMAL {
        r.layout_id = layout::FRAUD_AUTH;
        r.domain_id = domain_id;
    }
    r
}

// @spec NC-LIB-RT-060
#[test]
fn a_pipeline_built_from_facade_items_runs_and_commits() {
    let dir = std::env::temp_dir().join(format!("nanocrick-surface-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let egress = Shared::default();
    let recs = vec![rec(1, status::NORMAL, 3), rec(2, status::NORMAL, 3), rec(1, status::CHECKPOINT, 0), rec(0, status::END_OF_STREAM, 0)];
    let builder: nanocrick::PipelineBuilder = Pipeline::builder();
    let report: RunReport = builder
        .source(Records { recs, pos: 0 })
        .sink(egress.clone())
        .dlq(Shared::default())
        .savepoint(dir.join("sp"))
        .layout(layout::FRAUD_AUTH)
        .profile(profile::ACCOUNT)
        .slot_count(64)
        .operators(vec![Box::new(Count)])
        .partition(&[1])
        .build()
        .unwrap()
        .run()
        .unwrap();
    assert_eq!((report.records_in, report.records_out, report.epochs_committed, report.stop), (4, 2, 1, StopReason::EndOfStream));
    assert_eq!(egress.0.lock().unwrap().iter().map(|r| r.status_flag).collect::<Vec<_>>(), [status::ALERT, status::ALERT]);
    let header: nanocrick::SavepointHeader = nanocrick::savepoint::verify(&dir.join("sp.a")).unwrap();
    assert_eq!((header.epoch_id, header.profile_id, header.ingress_record_offset), (1, profile::ACCOUNT, 3));
    std::fs::remove_dir_all(&dir).unwrap();
}

// @spec NC-LIB-RT-060
#[test]
fn the_facade_reexports_the_abi_and_the_core_modules_under_their_names() {
    // Modules of nanocrick-core, under the facade.
    let _: fn(&WireRecord, u8, u16) -> WireRecord = nanocrick::forms::dlq_record;
    let _: fn(&WireRecord) -> WireRecord = nanocrick::forms::egress_record;
    let _: fn(&WireRecord, &nanocrick::validate::ValidationCtx) -> Result<(), u16> = nanocrick::validate::validate;
    let _: fn(&[u8]) -> [u8; 32] = nanocrick::savepoint::merkle_root;
    let _: fn(u64) -> u64 = nanocrick::state::page_count;
    let _: fn(&str) -> i32 = nanocrick::error::exit_code_of;
    let _ = nanocrick::cadence::CommitWindow::new(1);
    let _: Option<&dyn nanocrick::pipeline::Operator> = None;
    let _: fn(&mut dyn Sink, &mut dyn Sink, Option<&nanocrick::SavepointHeader>) -> Result<(), NcError> = nanocrick::restore::prepare_sinks;
    // The ABI crate, whole, as `nanocrick::abi`.
    assert_eq!(nanocrick::abi::NC_WIRE_RECORD_SIZE, std::mem::size_of::<WireRecord>());
    assert_eq!(nanocrick::abi::NC_STATE_SLOT_SIZE, std::mem::size_of::<StateSlot>());
    // Flat re-exports are the same items as the module paths.
    let t: nanocrick::state::StateTable = StateTable::new(2);
    let s: nanocrick::pipeline::SlotRef<'_> = t.slot(1);
    let _: nanocrick::AccountRef<'_> = s.account();
    let _: nanocrick::DirtyBitmap = nanocrick::state::DirtyBitmap::new(2);
    assert_eq!([PASS, EMIT, DROP, REJECT], [0, 1, 2, 3]);
    let _: Option<&dyn TickHandler> = None;
}
