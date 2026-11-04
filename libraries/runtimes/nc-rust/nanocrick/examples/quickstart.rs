//! Quickstart: your own records and state. A one-operator pipeline over an application layout and
//! an application profile, a committed savepoint, and a restart that resumes from it.
//!
//! `cargo run --example quickstart` (in `libraries/runtimes/nc-rust/nanocrick`).
use bytemuck::{Pod, Zeroable};
use nanocrick::abi::{layout, profile, record_crc32, status, NC_ABI_VERSION, NC_RECFLAG_CRC_PRESENT};
use nanocrick::prelude::*;
use std::path::Path;

/// This program's record layout, an application layout id (`0x80..=0xFF`). The envelope is the
/// ABI's: `domain_id` is the customer (the slot), `primary_value` the order amount in cents. The
/// payload is ours: bytes `0..4` hold the units ordered (`u32`, little-endian).
const ORDERS: u8 = layout::APP_FIRST;

/// This program's slot profile, an application profile id (`0x8000..=0xFFFF`).
const CUSTOMER: u16 = profile::APP_FIRST;

/// One customer's 64-byte slot, as this program lays it out.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Customer {
    orders: u64,
    units: u64,
    spent_cents: i64,
    _unused: [u8; 40],
}

/// Counts each customer's orders, units and spend, and emits the order that takes the customer
/// past 100 units. It owns slot bytes `0..24` (the three counters).
struct Loyalty;

impl Operator for Loyalty {
    fn info(&self) -> OpInfo {
        OpInfo {
            name: "quickstart.loyalty",
            abi_version: NC_ABI_VERSION,
            layout_id: ORDERS,
            profile_id: CUSTOMER,
            owned_slot_bytes: 0x00FF_FFFF,
            owned_scratch_bytes: 0,
            algebra: Algebra::default(),
        }
    }

    fn apply(&mut self, _ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
        let units = u64::from(rec.payload_u32(0));
        // `update` copies the owned bytes into a `Customer`, runs the closure, and writes the owned
        // bytes back: no reference into the shared state table is ever created.
        let crossed = slot.update(|c: &mut Customer| {
            let before = c.units;
            c.orders += 1;
            c.units += units;
            c.spent_cents = c.spent_cents.wrapping_add(rec.primary_value);
            before <= 100 && c.units > 100
        });
        if crossed {
            EMIT
        } else {
            DROP
        }
    }
}

/// An order record: `units` bought by `customer` for `cents`, with a CRC.
fn order(seq: u64, customer: u32, units: u32, cents: i64) -> WireRecord {
    let mut r: WireRecord = Zeroable::zeroed();
    r.sequence_id = seq;
    r.timestamp_ns = 1_700_000_000_000_000_000 + seq * 1_000_000;
    r.domain_id = customer;
    r.status_flag = status::NORMAL;
    r.layout_id = ORDERS;
    r.primary_value = cents;
    r.set_payload_u32(0, units);
    r.record_flags = NC_RECFLAG_CRC_PRESENT;
    r.record_crc32 = record_crc32(&r);
    r
}

/// A control record (CHECKPOINT carries its epoch in `sequence_id`).
fn control(status_flag: u8, seq: u64) -> WireRecord {
    let mut r: WireRecord = Zeroable::zeroed();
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
        .layout(ORDERS)
        .profile(CUSTOMER)
        .slot_count(16)
        .operators(vec![Box::new(Loyalty)])
        .build()?
        .run()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::temp_dir().join(format!("nanocrick-quickstart-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;

    // Epoch 1: customer 7 passes 100 units on its third order. Then a record of customer 99, which
    // is outside the 16 slots and is dead-lettered by host validation, and customer 9 passing 100.
    let mut input = vec![order(1, 7, 40, 4_000), order(2, 7, 50, 4_500), order(3, 9, 5, 100), order(4, 7, 30, 3_000)];
    input.push(control(status::CHECKPOINT, 1));
    input.extend([order(6, 99, 1, 50), order(7, 9, 200, 20_000)]);
    input.push(control(status::END_OF_STREAM, 0));
    std::fs::write(dir.join("in.bin"), bytemuck::cast_slice(&input))?;

    let report = run(&dir)?;
    println!("run: {report:?}");
    assert_eq!((report.records_in, report.records_out, report.records_dlq), (8, 2, 1));
    assert_eq!((report.epochs_committed, report.last_epoch, report.stop), (1, 1, StopReason::EndOfStream));

    for r in read_records(&dir.join("egress.bin"))? {
        println!("egress: sequence {} customer {} units {}", r.sequence_id, r.domain_id, r.payload_u32(0));
    }
    for r in read_records(&dir.join("dlq.bin"))? {
        println!("dlq: sequence {} reason {} op_index {:#04x}", r.sequence_id, r.dlq_reason, r.dlq_op_index);
    }

    // The CHECKPOINT committed epoch 1 to `sp.a` under this program's profile id; the slot bytes
    // are ours, the savepoint format and its Merkle check are the library's.
    let header = nanocrick::savepoint::verify(&dir.join("sp.a"))?;
    assert_eq!(header.profile_id, CUSTOMER);
    let file = std::fs::read(dir.join("sp.a"))?;
    let seven: Customer = bytemuck::pod_read_unaligned(&file[4096 + 7 * 64..4096 + 8 * 64]);
    println!(
        "savepoint sp.a: epoch {}, profile {:#06x}, customer 7: {} orders, {} units, {} cents",
        header.epoch_id, header.profile_id, seven.orders, seven.units, seven.spent_cents
    );

    // A second run restores epoch 1, truncates egress and DLQ to the committed offsets and replays
    // only the records after the barrier, so the output is the same as the first run's.
    let again = run(&dir)?;
    println!("rerun: {again:?}");
    assert_eq!((again.records_in, again.records_out, again.records_dlq, again.last_epoch), (3, 1, 1, 1));
    assert_eq!(read_records(&dir.join("egress.bin"))?.len(), 2);

    std::fs::remove_dir_all(&dir)?;
    Ok(())
}
