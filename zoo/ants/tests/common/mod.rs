#![allow(dead_code)]
use nc_ants::consts::{Params, RuleSet, RunConsts};
use nc_ants::dvr::DvrRing;
use nc_ants::frames::Frames;
use nc_ants::prng::SplitMix64;
use nc_ants::rules::AntRules;
use nc_ants::slots::{default_world, pack_cas, state, AntSlot, WorldSlot};
use nanocrick::StateTable;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

static N: AtomicU64 = AtomicU64::new(0);

/// A fresh, empty scratch directory under the target directory.
pub fn scratch(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("nc-ants-{name}-{}-{}", std::process::id(), N.fetch_add(1, Ordering::SeqCst)));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

pub const W: i32 = 100_000;
pub const H: i32 = 80_000;

pub fn consts() -> RunConsts {
    RunConsts { arena_w_mm: W, arena_h_mm: H, spawn_health: 100 }
}

pub fn world() -> WorldSlot {
    default_world(20)
}

/// A table of `slot_count` slots holding `w` at slot 0 and `ants`.
pub fn table(slot_count: u64, w: &WorldSlot, ants: &[(u32, AntSlot)]) -> StateTable {
    let t = StateTable::new(slot_count);
    t.write_slot(0, bytemuck::cast_ref(w));
    for (i, a) in ants {
        t.write_slot(*i, bytemuck::cast_ref(a));
    }
    t
}

pub fn handler(rules: RuleSet, slot_count: u64) -> AntRules {
    let bytes = slot_count as usize * 64;
    AntRules::new(rules, consts(), slot_count, 20, Arc::new(Mutex::new(DvrRing::new(0, bytes))), Arc::new(Frames::new(bytes)))
}

pub fn slot(t: &StateTable, i: u32) -> AntSlot {
    bytemuck::cast(t.read_slot(i))
}

pub fn ant(colony: u32, st: u32, x: i32, y: i32) -> AntSlot {
    AntSlot {
        pos_x_mm: x,
        pos_y_mm: y,
        colony_and_state: pack_cas(colony, st, 0),
        health: 100,
        rng_state: 0x1234_5678 ^ (x as u32).wrapping_mul(31) ^ (y as u32),
        home_x_mm: x,
        home_y_mm: y,
        ..AntSlot::default()
    }
}

/// A random population in a small arena, clustered so that neighbours, fights and alarms occur.
pub fn random_ants(seed: u64, n: u32, slot_count: u64) -> Vec<(u32, AntSlot)> {
    let mut r = SplitMix64(seed);
    let mut out = Vec::new();
    for i in 1..=n {
        if r.next() % 10 == 0 {
            continue; // EMPTY
        }
        let st = [state::IDLE, state::FORAGE, state::CARRY, state::FIGHT, state::DEAD][(r.next() % 5) as usize];
        let colony = (r.next() & 1) as u32;
        let cx = (r.next() % 4) as i32 * 4_000 + 40_000;
        let x = (cx + (r.next() % 6_000) as i32 - 3_000).clamp(0, W - 1);
        let y = ((r.next() % 8_000) as i32 + 36_000).clamp(0, H - 1);
        let target = if st == state::FIGHT { (r.next() % slot_count.min(u64::from(n) + 1)) as u32 } else { 0 };
        let a = AntSlot {
            pos_x_mm: x,
            pos_y_mm: y,
            vel_x_mm_s: (r.next() % 30_000) as i32 - 15_000,
            vel_y_mm_s: (r.next() % 30_000) as i32 - 15_000,
            colony_and_state: pack_cas(colony, st, target),
            health: (r.next() % 30) as i32 - 5,
            pheromone_timer: if r.next() % 3 == 0 { (r.next() % 50) as u32 } else { 0 },
            rng_state: r.next() as u32,
            home_x_mm: if colony == 0 { 25_000 } else { 75_000 },
            home_y_mm: 40_000,
            rage: (r.next() % 300) as u32,
            swarm_bias: r.next() as i32 & 0x0FFF_0FFF,
            _reserved: [0; 16],
        };
        out.push((i, a));
    }
    out
}

/// Default small-run parameters.
pub fn params(ants: u32) -> Params {
    Params { ants, seed: 7, tick_hz: 20, checkpoint_every: 4, arena_w_mm: 400_000, arena_h_mm: 300_000, spawn_health: 30, rules: RuleSet::Basic }
}

/// `savepoint export` of `dir/ants` into a scratch file; returns the file's bytes.
pub fn export(dir: &std::path::Path) -> Vec<u8> {
    let out = dir.join("export.bin");
    nanocrick::savepoint::export(&dir.join("ants"), &out).unwrap();
    let b = std::fs::read(&out).unwrap();
    std::fs::remove_file(&out).unwrap();
    b
}

/// The slot region of an exported savepoint image.
pub fn slot_region(image: &[u8], slot_count: u64) -> &[u8] {
    &image[4096..4096 + slot_count as usize * 64]
}

use nc_ants::zoo::{HeadlessOpts, HeadlessReport, Zoo};

/// A fresh run directory with its manifest written.
pub fn fresh_zoo(name: &str, p: &Params, depth: usize) -> Zoo {
    let dir = scratch(name);
    let z = Zoo::new(&dir, *p, depth);
    z.write_manifest(p).unwrap();
    z
}

/// A headless run of `z` built with `stop_at_epoch(k)`.
pub fn run_to_epoch(z: &Zoo, k: u64) -> HeadlessReport {
    z.run_headless(HeadlessOpts { stop_at_epoch: Some(k), ..HeadlessOpts::default() }).unwrap()
}

/// "The export at epoch `k`" of a fresh run of `p` (ants-design §10.1).
pub fn export_at(p: &Params, k: u64) -> Vec<u8> {
    let z = fresh_zoo("epoch", p, 0);
    run_to_epoch(&z, k);
    export(&z.dir)
}
