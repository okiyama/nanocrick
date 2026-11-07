//! `ants.command` on a one-operator pipeline over hand-built records (ants-design §5.1, §10.1).
mod common;
use common::*;
use nanocrick::abi::{dlq, status};
use nanocrick::prelude::*;
use nc_ants::command::{checkpoint_record, set_rules_record, spawn_record, AntsCommand, CMD_SET_RULES, CMD_SPAWN};
use nc_ants::slots::{default_world, pack_cas, state, AntSlot, WorldSlot, LAYOUT_ANT_COMMAND, PROFILE_ANT};

const SC: u64 = 1024;

/// Runs `recs` (sequence ids set to their index) then a CHECKPOINT through `ants.command`;
/// returns the committed slot region and the DLQ records.
fn run(recs: &[WireRecord]) -> (Vec<u8>, Vec<WireRecord>) {
    let dir = scratch("cmd");
    let mut all: Vec<WireRecord> = recs.to_vec();
    for (i, r) in all.iter_mut().enumerate() {
        r.sequence_id = i as u64;
    }
    all.push(checkpoint_record(1, 0));
    std::fs::write(dir.join("in.bin"), bytemuck::cast_slice::<WireRecord, u8>(&all)).unwrap();
    let p = Pipeline::builder()
        .source(FileSource::open(&dir.join("in.bin")).unwrap())
        .sink(FileSink::open(&dir.join("egress.bin")).unwrap())
        .dlq(FileSink::open(&dir.join("dlq.bin")).unwrap())
        .savepoint(dir.join("ants"))
        .layout(LAYOUT_ANT_COMMAND)
        .profile(PROFILE_ANT)
        .slot_count(SC)
        .operators(vec![Box::new(AntsCommand::new(consts()))])
        .verify_ownership(true)
        .build()
        .unwrap();
    let rep = p.run().unwrap();
    assert_eq!(rep.records_out, 0, "every accepted command is dropped");
    assert_eq!(std::fs::metadata(dir.join("egress.bin")).unwrap().len(), 0);
    let img = export(&dir);
    let d = std::fs::read(dir.join("dlq.bin")).unwrap();
    let dl: Vec<WireRecord> = bytemuck::pod_collect_to_vec(&d);
    (slot_region(&img, SC).to_vec(), dl)
}

fn slot_of(region: &[u8], i: usize) -> AntSlot {
    bytemuck::pod_read_unaligned(&region[i * 64..i * 64 + 64])
}

// @spec NC-ZOO-ANTS-SIM-002
#[test]
fn the_operator_declares_the_zoo_layout_profile_and_whole_slot_ownership() {
    let i = AntsCommand::new(consts()).info();
    assert_eq!((i.name, i.layout_id, i.profile_id, i.owned_slot_bytes, i.owned_scratch_bytes), ("ants.command", 0x90, 0x8010, u64::MAX, 0));
}

// @spec NC-ZOO-ANTS-SIM-003
#[test]
fn set_rules_writes_the_world_slot_with_version_one() {
    let mut w = default_world(20);
    w.sense_radius_mm = 1 << 20;
    w.forage_radius_mm = 1 << 30;
    w.swarm_speed_mm_s = 32_767;
    let (region, dlq) = run(&[set_rules_record(&w)]);
    assert!(dlq.is_empty());
    let got: WorldSlot = bytemuck::pod_read_unaligned(&region[..64]);
    assert_eq!(got, WorldSlot { version: 1, ..w });
}

// @spec NC-ZOO-ANTS-SIM-004
#[test]
fn spawn_fills_an_empty_or_dead_slot_and_leaves_an_alive_one() {
    let c = consts();
    let rec1 = spawn_record(5, 100, 200, 1, 0xDEAD_BEEF, (300, 400));
    let again = spawn_record(5, 1, 2, 0, 7, (3, 4)); // slot 5 is alive now: no change
    let (region, dlq) = run(&[rec1, again]);
    assert!(dlq.is_empty());
    let s = slot_of(&region, 5);
    let want = AntSlot {
        pos_x_mm: 100,
        pos_y_mm: 200,
        colony_and_state: pack_cas(1, state::IDLE, 0),
        health: c.spawn_health,
        rng_state: 0xDEAD_BEEF,
        home_x_mm: 300,
        home_y_mm: 400,
        ..AntSlot::default()
    };
    assert_eq!(s, want);
    // Into a DEAD slot: a hand-built DEAD ant via a fresh table is not reachable through commands
    // alone, so the operator is applied to a slot whose state byte says DEAD.
    let t = StateTable::new(SC);
    let mut dead = AntSlot { colony_and_state: pack_cas(0, state::DEAD, 9), health: -4, rage: 77, swarm_bias: 5, ..AntSlot::default() };
    dead._reserved[3] = 1;
    t.write_slot(8, bytemuck::cast_ref(&dead));
    let mut op = AntsCommand::new(c);
    let ctx = OpCtx { epoch_id: 0, op_index: 0, op_count: 1, abi_version: 1, _reserved: 0 };
    let mut r = spawn_record(8, 10, 20, 0, 3, (30, 40));
    assert_eq!(op.apply(&ctx, &mut r, t.slot(8)), DROP);
    let s: AntSlot = bytemuck::cast(t.read_slot(8));
    assert_eq!(s, AntSlot { pos_x_mm: 10, pos_y_mm: 20, colony_and_state: pack_cas(0, state::IDLE, 0), health: c.spawn_health, rng_state: 3, home_x_mm: 30, home_y_mm: 40, ..AntSlot::default() });
    // Alive slots of every alive state are left alone.
    for st in [state::IDLE, state::FORAGE, state::CARRY, state::FIGHT] {
        let a = AntSlot { colony_and_state: pack_cas(1, st, 2), health: 1, ..AntSlot::default() };
        t.write_slot(9, bytemuck::cast_ref(&a));
        let mut r = spawn_record(9, 10, 20, 0, 3, (30, 40));
        assert_eq!(op.apply(&ctx, &mut r, t.slot(9)), DROP);
        assert_eq!(t.read_slot(9), *bytemuck::cast_ref::<AntSlot, [u8; 64]>(&a));
    }
}

// @spec NC-ZOO-ANTS-SIM-005
#[test]
fn malformed_commands_are_rejected_before_any_write() {
    let w = default_world(20);
    let ok_spawn = spawn_record(3, 10, 10, 0, 1, (5, 5));
    let mut bad: Vec<(&str, WireRecord)> = Vec::new();
    let mut r = ok_spawn;
    r.category_code = 0;
    bad.push(("unknown category 0", r));
    let mut r = ok_spawn;
    r.category_code = 3;
    bad.push(("unknown category 3", r));
    let mut r = ok_spawn;
    r.payload[8] = 1;
    bad.push(("spawn payload byte 8", r));
    let mut r = ok_spawn;
    r.payload[63] = 1;
    bad.push(("spawn payload byte 63", r));
    let mut r = set_rules_record(&w);
    r.payload[32] = 1;
    bad.push(("set_rules payload byte 32", r));
    let mut r = set_rules_record(&w);
    r.domain_id = 1;
    bad.push(("set_rules at domain 1", r));
    // Every SET_RULES field just outside its range.
    let ranges: [(&str, fn(&mut WorldSlot) -> &mut u32, u32, u32); 12] = [
        ("sense", |w| &mut w.sense_radius_mm, 1, 1 << 20),
        ("dt", |w| &mut w.dt_ms, 1, 1000),
        ("max_speed", |w| &mut w.max_speed_mm_s, 0, 1 << 20),
        ("jitter", |w| &mut w.jitter_mm_s, 0, 1 << 20),
        ("bite_damage", |w| &mut w.bite_damage, 0, 1 << 20),
        ("bite_radius", |w| &mut w.bite_radius_mm, 0, 1 << 20),
        ("rage_div", |w| &mut w.rage_div, 1, 1 << 20),
        ("rage_max", |w| &mut w.rage_max, 0, 1 << 20),
        ("forage_radius", |w| &mut w.forage_radius_mm, 0, 1 << 30),
        ("nest_radius", |w| &mut w.nest_radius_mm, 0, 1 << 30),
        ("pheromone_ticks", |w| &mut w.pheromone_ticks, 0, 1 << 20),
        ("swarm_speed", |w| &mut w.swarm_speed_mm_s, 0, 32_767),
    ];
    let mut names = Vec::new();
    for (name, f, lo, hi) in ranges {
        let mut x = w;
        *f(&mut x) = hi + 1;
        names.push((format!("{name} above"), set_rules_record(&x)));
        if lo > 0 {
            let mut x = w;
            *f(&mut x) = lo - 1;
            names.push((format!("{name} below"), set_rules_record(&x)));
        }
        let mut x = w;
        *f(&mut x) = u32::MAX; // negative as i32 for the a..d fields
        names.push((format!("{name} max"), set_rules_record(&x)));
    }
    let mut r = ok_spawn;
    r.domain_id = 0;
    bad.push(("spawn at slot 0", r));
    bad.push(("colony 2", spawn_record(3, 10, 10, 2, 1, (5, 5))));
    bad.push(("colony -1", spawn_record(3, 10, 10, u32::MAX, 1, (5, 5))));
    bad.push(("x = w", spawn_record(3, W, 10, 0, 1, (5, 5))));
    bad.push(("y = h", spawn_record(3, 10, H, 0, 1, (5, 5))));
    bad.push(("x < 0", spawn_record(3, -1, 10, 0, 1, (5, 5))));
    bad.push(("home x = w", spawn_record(3, 10, 10, 0, 1, (W, 5))));
    bad.push(("home y < 0", spawn_record(3, 10, 10, 0, 1, (5, -1))));
    let mut all: Vec<(String, WireRecord)> = bad.into_iter().map(|(n, r)| (n.to_string(), r)).collect();
    all.extend(names);
    for (name, r) in &all {
        let (region, dlq) = run(std::slice::from_ref(r));
        assert_eq!(dlq.len(), 1, "{name}: not dead-lettered");
        assert_eq!((dlq[0].dlq_reason, dlq[0].dlq_op_index), (dlq::OPERATOR_REJECT, 0), "{name}");
        assert!(region.iter().all(|&b| b == 0), "{name}: wrote a slot byte");
    }
    // The boundary values themselves are accepted.
    let (_, dlq) = run(&[spawn_record(3, W - 1, H - 1, 1, 1, (0, H - 1)), spawn_record(4, 0, 0, 0, 1, (W - 1, 0))]);
    assert!(dlq.is_empty());
    let _ = (CMD_SET_RULES, CMD_SPAWN, status::NORMAL);
}

// @spec NC-ZOO-ANTS-SIM-002
#[test]
fn the_zoo_pipeline_commits_profile_0x8010_slots_and_writes_the_run_files() {
    let p = params(1_500);
    let z = fresh_zoo("sim002", &p, 0);
    let r = z.run_headless(nc_ants::zoo::HeadlessOpts { ticks: Some(8), ..Default::default() }).unwrap();
    assert_eq!((r.slot_count, r.last_epoch), (2048, 2));
    assert_eq!(nc_ants::slots::slot_count_for(1_500), 2048);
    assert_eq!(nc_ants::slots::slot_count_for(1_023), 1024);
    assert_eq!(nc_ants::slots::slot_count_for(1_024), 2048);
    let h = nanocrick::savepoint::verify(&z.dir.join("ants.b")).unwrap();
    assert_eq!((h.profile_id, h.slot_count, h.epoch_id), (PROFILE_ANT, 2048, 2));
    for f in ["ants.a", "ants.b", "ingress.bin", "egress.bin", "dlq.bin", "manifest"] {
        assert!(z.dir.join(f).exists(), "{f}");
    }
    assert_eq!(std::fs::metadata(z.dir.join("egress.bin")).unwrap().len(), 0);
    assert_eq!(std::fs::metadata(z.dir.join("dlq.bin")).unwrap().len(), 0, "every generated command is valid");
    let _ = status::NORMAL;
}
