//! `petri.command` on a one-operator pipeline over hand-built records (petri-design §5.1).
mod common;
use common::*;
use nanocrick::abi::{dlq, status};
use nanocrick::prelude::*;
use nc_petri::command::{checkpoint_record, seed_record, PetriCommand};
use nc_petri::slots::{kind, CellSlot, LAYOUT_PETRI_COMMAND, PROFILE_CELL};

// A 30 × 30 grid: 900 cells in 1024 slots, so slots 900..1024 are padding.
const W: u32 = 30;
const CELLS: u64 = 900;
const SC: u64 = 1024;
const SPAWN: u32 = 4096;

/// Runs `pre` (slots written before the run, through a first commit), then `recs` and a
/// CHECKPOINT through `petri.command`; returns the committed slot region and the DLQ records.
fn run(pre: &[(u32, CellSlot)], recs: &[WireRecord]) -> (Vec<u8>, Vec<WireRecord>) {
    let dir = scratch("cmd");
    let mut all: Vec<WireRecord> = recs.to_vec();
    for (i, r) in all.iter_mut().enumerate() {
        r.sequence_id = i as u64;
    }
    all.push(checkpoint_record(1, 0));
    std::fs::write(dir.join("in.bin"), bytemuck::cast_slice::<WireRecord, u8>(&all)).unwrap();
    let pre: Vec<(u32, CellSlot)> = pre.to_vec();
    let mut first = true;
    let handler = move |_t: u64, _ts: u64, st: &StateTable| {
        if std::mem::take(&mut first) {
            for (i, c) in &pre {
                st.write_slot(*i, bytemuck::cast_ref(c));
            }
        }
    };
    // A leading TICK places the pre-existing cells (the handler writes them), so the commands
    // see them.
    let mut with_tick = vec![nc_petri::command::tick_record(1, 0)];
    with_tick.extend(all);
    for (i, r) in with_tick.iter_mut().enumerate() {
        if r.status_flag == status::NORMAL {
            r.sequence_id = i as u64;
        }
    }
    std::fs::write(dir.join("in.bin"), bytemuck::cast_slice::<WireRecord, u8>(&with_tick)).unwrap();
    let p = Pipeline::builder()
        .source(FileSource::open(&dir.join("in.bin")).unwrap())
        .sink(FileSink::open(&dir.join("egress.bin")).unwrap())
        .dlq(FileSink::open(&dir.join("dlq.bin")).unwrap())
        .savepoint(dir.join("petri"))
        .layout(LAYOUT_PETRI_COMMAND)
        .profile(PROFILE_CELL)
        .slot_count(SC)
        .operators(vec![Box::new(PetriCommand::new(CELLS, SPAWN))])
        .partition(&[1])
        .tick_handler(handler)
        .verify_ownership(true)
        .build()
        .unwrap();
    let rep = p.run().unwrap();
    assert_eq!(rep.records_out, 0, "every accepted command is dropped");
    assert_eq!(std::fs::metadata(dir.join("egress.bin")).unwrap().len(), 0);
    let img = export(&dir);
    let dl: Vec<WireRecord> = bytemuck::pod_collect_to_vec(&std::fs::read(dir.join("dlq.bin")).unwrap());
    (slot_region(&img, SC).to_vec(), dl)
}

fn cell(region: &[u8], i: usize) -> CellSlot {
    bytemuck::pod_read_unaligned(&region[i * 64..i * 64 + 64])
}

// @spec NC-ZOO-PETRI-SIM-003
#[test]
fn the_operator_declares_the_petri_layout_profile_and_whole_slot_ownership() {
    let i = PetriCommand::new(CELLS, SPAWN).info();
    assert_eq!((i.name, i.layout_id, i.profile_id, i.owned_slot_bytes, i.owned_scratch_bytes), ("petri.command", 0x91, 0x8011, u64::MAX, 0));
}

// @spec NC-ZOO-PETRI-SIM-004
#[test]
fn seed_writes_an_empty_or_remains_cell_live_and_leaves_a_live_one() {
    let g = [1, 2, 3, 4, 5, 6, 7, 8];
    let remains = CellSlot { kind: kind::REMAINS, color: [9, 9, 9], energy: 77, lineage: 5, generation: 3, ..CellSlot::default() };
    let liv = live([9; 8], [1, 1, 1], 5, 6);
    let recs = [
        seed_record(5, g, [10, 20, 30], 0xDEAD_BEEF),
        seed_record(6, g, [40, 50, 60], 0x1234_5678),
        seed_record(7, g, [70, 80, 90], 1),
        seed_record(5, [0; 8], [0; 3], 2), // slot 5 is LIVE now: unchanged
    ];
    let (region, dlq) = run(&[(6, remains), (7, liv)], &recs);
    assert!(dlq.is_empty(), "{dlq:?}");
    let want = |color: [u8; 3], rng: u32| CellSlot { kind: kind::LIVE, color, energy: SPAWN, rng_state: rng, genome: g, heading: 1, ..CellSlot::default() };
    assert_eq!(cell(&region, 5), want([10, 20, 30], 0xDEAD_BEEF));
    assert_eq!(cell(&region, 6), want([40, 50, 60], 0x1234_5678), "a seed overwrites REMAINS");
    assert_eq!(cell(&region, 7), liv, "a seed onto a LIVE cell changes nothing");
}

// @spec NC-ZOO-PETRI-SIM-005, NC-ZOO-PETRI-SIM-006
#[test]
fn malformed_commands_are_rejected_before_any_write() {
    let base = seed_record(3, [1; 8], [2; 3], 4);
    let mut bad = Vec::new();
    let mut r = base;
    r.category_code = 2;
    bad.push(r);
    let mut r = base;
    r.primary_value = 1;
    bad.push(r);
    let mut r = base;
    r.secondary_value |= 1 << 32;
    bad.push(r);
    for k in 11..64 {
        let mut r = base;
        r.payload[k] = 1;
        bad.push(r);
    }
    for d in [CELLS as u32, SC as u32 - 1] {
        let mut r = base;
        r.domain_id = d; // padding slot: below slot_count, so it reaches the operator
        bad.push(r);
    }
    let n = bad.len();
    let (region, dlq) = run(&[], &bad);
    assert_eq!(dlq.len(), n, "every malformed command is dead-lettered");
    assert!(dlq.iter().all(|d| d.dlq_reason == dlq::OPERATOR_REJECT && d.dlq_op_index == 0));
    assert!(region.iter().all(|&b| b == 0), "no slot byte was written");
    let _ = W;
}

// @spec NC-ZOO-PETRI-SIM-047
#[test]
fn a_seed_beyond_slot_count_is_dead_lettered_by_host_validation() {
    let mut r = seed_record(3, [1; 8], [2; 3], 4);
    r.domain_id = SC as u32;
    let (region, dlq) = run(&[], &[r]);
    assert_eq!(dlq.len(), 1);
    assert_eq!((dlq[0].dlq_reason, dlq[0].dlq_op_index), (dlq::DOMAIN_OUT_OF_RANGE, 0xFF));
    assert!(region.iter().all(|&b| b == 0));
}
