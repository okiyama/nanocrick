//! Quickstart: a one-operator pipeline over a file of records, a committed savepoint, and a
//! restart that resumes from it.
//!
//! `cargo run --example quickstart` (in `libraries/runtimes/nc-rust/nanocrick`).
use nanocrick::abi::{bytemuck, layout, profile, record_crc32, status, NC_ABI_VERSION, NC_RECFLAG_CRC_PRESENT};
use nanocrick::prelude::*;
use std::path::Path;

/// Sums each account's spend and emits the record that first takes the account's total past a
/// limit. It owns `total_spend_cents` (slot bytes 0..7) and `risk_flags[0]` (byte 32) of the
/// `ACCOUNT` slot profile, and no `op_scratch` byte.
struct SpendLimit {
    limit_cents: i64,
}

impl Operator for SpendLimit {
    fn info(&self) -> OpInfo {
        OpInfo {
            name: "quickstart.spend_limit",
            abi_version: NC_ABI_VERSION,
            layout_id: layout::FRAUD_AUTH,
            profile_id: profile::ACCOUNT,
            owned_slot_bytes: 0x0000_0001_0000_00FF,
            owned_scratch_bytes: 0,
            algebra: Algebra::default(),
        }
    }

    fn apply(&mut self, _ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
        let account = slot.account();
        let total = account.total_spend_cents().wrapping_add(rec.primary_value);
        account.set_total_spend_cents(total);
        if total > self.limit_cents && account.risk_flag(0) == 0 {
            account.set_risk_flag(0, 1);
            EMIT
        } else {
            DROP
        }
    }
}

/// A data record: `amount_cents` spent by `account`, with a CRC.
fn spend(seq: u64, account: u32, amount_cents: i64) -> WireRecord {
    let mut r: WireRecord = bytemuck::Zeroable::zeroed();
    r.sequence_id = seq;
    r.timestamp_ns = 1_700_000_000_000_000_000 + seq * 1_000_000;
    r.domain_id = account;
    r.status_flag = status::NORMAL;
    r.layout_id = layout::FRAUD_AUTH;
    r.primary_value = amount_cents;
    r.record_flags = NC_RECFLAG_CRC_PRESENT;
    r.record_crc32 = record_crc32(&r);
    r
}

/// A control record (CHECKPOINT carries its epoch in `sequence_id`).
fn control(status_flag: u8, seq: u64) -> WireRecord {
    let mut r: WireRecord = bytemuck::Zeroable::zeroed();
    r.sequence_id = seq;
    r.status_flag = status_flag;
    r
}

fn read_records(path: &Path) -> std::io::Result<Vec<WireRecord>> {
    Ok(std::fs::read(path)?.chunks_exact(128).map(bytemuck::pod_read_unaligned).collect())
}

fn run(dir: &Path) -> Result<RunReport, NcError> {
    Pipeline::builder()
        .source(FileSource::open(&dir.join("in.bin"))?)
        .sink(FileSink::open(&dir.join("egress.bin"))?)
        .dlq(FileSink::open(&dir.join("dlq.bin"))?)
        .savepoint(dir.join("sp"))
        .layout(layout::FRAUD_AUTH)
        .profile(profile::ACCOUNT)
        .slot_count(16)
        .operators(vec![Box::new(SpendLimit { limit_cents: 10_000 })])
        .build()?
        .run()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::temp_dir().join(format!("nanocrick-quickstart-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;

    // Epoch 1: account 7 passes the limit on its third record. Then account 99, which is outside
    // the 16 slots and is dead-lettered by host validation, and account 9 passing the limit.
    let mut input = vec![spend(1, 7, 4_000), spend(2, 7, 4_500), spend(3, 9, 100), spend(4, 7, 3_000)];
    input.push(control(status::CHECKPOINT, 1));
    input.extend([spend(6, 99, 50), spend(7, 9, 20_000)]);
    input.push(control(status::END_OF_STREAM, 0));
    std::fs::write(dir.join("in.bin"), bytemuck::cast_slice(&input))?;

    let report = run(&dir)?;
    println!("run: {report:?}");
    assert_eq!((report.records_in, report.records_out, report.records_dlq), (8, 2, 1));
    assert_eq!((report.epochs_committed, report.last_epoch, report.stop), (1, 1, StopReason::EndOfStream));

    for r in read_records(&dir.join("egress.bin"))? {
        println!("egress: sequence {} account {} status {:#04x}", r.sequence_id, r.domain_id, r.status_flag);
    }
    for r in read_records(&dir.join("dlq.bin"))? {
        println!("dlq: sequence {} reason {} op_index {:#04x}", r.sequence_id, r.dlq_reason, r.dlq_op_index);
    }

    // The CHECKPOINT committed epoch 1 to `sp.a`; END_OF_STREAM commits nothing.
    let header = nanocrick::savepoint::verify(&dir.join("sp.a"))?;
    let root: String = header.state_root.iter().map(|b| format!("{b:02x}")).collect();
    println!("savepoint sp.a: epoch {} ingress offset {} state_root {root}", header.epoch_id, header.ingress_record_offset);

    // A second run restores epoch 1, truncates egress and DLQ to the committed offsets and
    // replays only the records after the barrier, so the output is the same as the first run's.
    let again = run(&dir)?;
    println!("rerun: {again:?}");
    assert_eq!((again.records_in, again.records_out, again.records_dlq, again.last_epoch), (3, 1, 1, 1));
    assert_eq!(read_records(&dir.join("egress.bin"))?.len(), 2);

    std::fs::remove_dir_all(&dir)?;
    Ok(())
}
