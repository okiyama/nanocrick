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

// @spec NC-CORE-RT-060
#[test]
fn a_pipeline_built_from_facade_items_runs_and_commits() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("nanocrick-surface");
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

/// Takes the `nanocrick-core` and `nanocrick-abi` items by their own paths: passing the facade's
/// root and prelude items here compiles only if they are the same items, not copies.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn same_items(
    _: Option<(&CoreWire, &nc_core::nc_abi::StateSlot, &nc_core::nc_abi::SavepointHeader, &nc_core::nc_abi::OpCtx)>,
    _: Option<(&nc_core::state::StateTable, &nc_core::state::DirtyBitmap, &nc_core::NcError)>,
    _: Option<(nc_core::pipeline::Pipeline, nc_core::pipeline::PipelineBuilder, Box<dyn nc_core::pipeline::Operator>, nc_core::pipeline::OpInfo)>,
    _: Option<(nc_core::pipeline::Algebra, nc_core::pipeline::SlotRef<'static>, nc_core::pipeline::AccountRef<'static>, Box<dyn nc_core::pipeline::TickHandler>)>,
    _: Option<(Box<dyn nc_core::pipeline::Source>, Box<dyn nc_core::pipeline::Sink>, nc_core::pipeline::FileSource, nc_core::pipeline::FileSink)>,
    _: Option<(nc_core::pipeline::RunReport, nc_core::pipeline::StopReason, nc_core::pipeline::Verdict)>,
    _: Option<(nc_core::pipeline::MarkingTable<'static>, Box<dyn nc_core::pipeline::MarkingTickHandler>)>,
) {
}
type CoreWire = nc_core::nc_abi::WireRecord;

// @spec NC-CORE-RT-060
#[test]
fn the_root_and_prelude_items_are_the_core_items_themselves() {
    use nanocrick::{
        AccountRef, Algebra, DirtyBitmap, FileSink, FileSource, MarkingTable, MarkingTickHandler, NcError, OpCtx, OpInfo, Operator, Pipeline, PipelineBuilder,
        RunReport, SavepointHeader, Sink, SlotRef, Source, StateSlot, StateTable, StopReason, TickHandler, Verdict, WireRecord,
        DROP, EMIT, PASS, REJECT,
    };
    type Root = (
        Option<(&'static WireRecord, &'static StateSlot, &'static SavepointHeader, &'static OpCtx)>,
        Option<(&'static StateTable, &'static DirtyBitmap, &'static NcError)>,
        Option<(Pipeline, PipelineBuilder, Box<dyn Operator>, OpInfo)>,
        Option<(Algebra, SlotRef<'static>, AccountRef<'static>, Box<dyn TickHandler>)>,
        Option<(Box<dyn Source>, Box<dyn Sink>, FileSource, FileSink)>,
        Option<(RunReport, StopReason, Verdict)>,
        Option<(MarkingTable<'static>, Box<dyn MarkingTickHandler>)>,
    );
    let r: Root = (None, None, None, None, None, None, None);
    same_items(r.0, r.1, r.2, r.3, r.4, r.5, r.6);
    assert_eq!([PASS, EMIT, DROP, REJECT], [nc_core::pipeline::PASS, nc_core::pipeline::EMIT, nc_core::pipeline::DROP, nc_core::pipeline::REJECT]);
    {
        use nanocrick::prelude::*;
        type Prelude = (
            Option<(&'static WireRecord, &'static StateSlot, &'static OpCtx, &'static StateTable, &'static NcError)>,
            Option<(Pipeline, Box<dyn Operator>, OpInfo, Algebra, SlotRef<'static>, Box<dyn TickHandler>)>,
            Option<(Box<dyn Source>, Box<dyn Sink>, FileSource, FileSink, RunReport, StopReason, Verdict)>,
            Option<(MarkingTable<'static>, Box<dyn MarkingTickHandler>)>,
        );
        let p: Prelude = (None, None, None, None);
        let _ = (p, [PASS, EMIT, DROP, REJECT]);
    }
    // The abi module is the nanocrick-abi crate itself.
    let w: nanocrick::abi::WireRecord = nanocrick::abi::bytemuck::Zeroable::zeroed();
    let _: &nc_core::nc_abi::WireRecord = &w;
}

// @spec NC-CORE-RT-060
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

/// The first ```rust block of a Markdown file.
fn first_rust_block(md: &str) -> &str {
    let start = md.find("```rust").expect("a rust block");
    let body = &md[start..];
    let body = &body[body.find('\n').unwrap() + 1..];
    &body[..body.find("```").unwrap()]
}

/// The repository README shows the same quickstart as the crate README, which the doctests compile.
// @spec NC-CORE-RT-060
#[test]
fn the_repository_readme_quickstart_is_the_crate_readme_quickstart() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let crate_readme = std::fs::read_to_string(dir.join("README.md")).unwrap();
    let repo_readme = std::fs::read_to_string(dir.join("../../README.md")).unwrap();
    assert_eq!(first_rust_block(&repo_readme), first_rust_block(&crate_readme));
}
