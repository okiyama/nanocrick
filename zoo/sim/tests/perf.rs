//! Timing harness (not part of the suite): `cargo test --release --test perf -- --ignored --nocapture`.
mod common;
use common::*;
use nc_abi::{bytemuck, EntityState};
use nc_datagen::SplitMix64;
use nc_zoo::consts::*;
use nc_zoo::sim::{Ingest, Sim};
use std::time::Instant;

/// `n` boids written straight into the table (a SPAWN bucket holds 256), then timed ticks.
#[test]
#[ignore = "timing harness"]
fn per_tick_time_at_8192_boids() {
    let n = 8192u32;
    let mut sim = Sim::new(B + n).unwrap();
    let mut rng = SplitMix64::new(0x5045_5246);
    let range = W * 8 / 10;
    for k in 0..n {
        let mut r = [0u64; 4];
        r.iter_mut().for_each(|x| *x = rng.next());
        let p = |x: u64| (x % (2 * range as u64 + 1)) as i64 as i32 - range as i32;
        let v = |x: u64| (x % 3001) as i32 - 1500;
        let z = ((rng.next() % (1 << 23)) as i32) + (4 << 20);
        let e = EntityState {
            pos_x_um: p(r[0]),
            pos_y_um: p(r[1]),
            vel_x_mm_s: v(r[2]),
            vel_y_mm_s: v(r[3]),
            rotation_mrad: 0,
            health: 3,
            entity_type: BOID,
            anim_state: 0,
            state_flags: ALIVE,
            owner_player_id: 1,
            last_ability_tick: 0,
            pos_z_um: z,
            vel_z_mm_s: v(rng.next()) / 3,
            _reserved: [0; 16],
        };
        sim.state_table().write_slot(B + k, bytemuck::bytes_of(&e).try_into().unwrap());
    }
    let mut enc = nc_zoo::encode::Encoder::new();
    for t in 0..10u64 {
        assert_eq!(sim.ingest(&tick_rec(&mut enc, t)), Ingest::Tick);
    }
    let ticks = 200u64;
    let t0 = Instant::now();
    for t in 10..10 + ticks {
        sim.ingest(&tick_rec(&mut enc, t));
    }
    let per_tick = t0.elapsed() / ticks as u32;
    println!("8192 boids: {per_tick:?} per live tick ({} alive)", sim.alive(BOID));
    let late = Cmd::set_rot(B, 5).at(sim.current_tick() - 63).rec(&mut enc);
    let t1 = Instant::now();
    assert_eq!(sim.ingest(&late), Ingest::Replayed);
    println!("63-tick rollback and replay: {:?}", t1.elapsed());
}
