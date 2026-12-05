//! The GPU path (ants-design §6): the headless offscreen frame on the software adapter.
mod common;
use common::*;
use nc_ants::consts::RunConsts;
use nc_ants::render::{self, Caps, Offscreen, BACKGROUND, SHADER};
use nc_ants::slots::{pack_cas, state, AntSlot};

const SC: usize = 1024;

fn frame(ants: &[(usize, AntSlot)]) -> Vec<u8> {
    let mut f = vec![AntSlot::default(); SC];
    for (i, a) in ants {
        f[*i] = *a;
    }
    bytemuck::cast_slice(&f).to_vec()
}

/// A 256 000 × 256 000 mm arena: one viewport pixel per 1 000 mm.
fn arena() -> RunConsts {
    RunConsts { arena_w_mm: 256_000, arena_h_mm: 256_000, spawn_health: 1 }
}

fn at(colony: u32, st: u32, px: i32, py: i32) -> AntSlot {
    AntSlot { pos_x_mm: px * 1_000 + 500, pos_y_mm: py * 1_000 + 500, colony_and_state: pack_cas(colony, st, 0), health: 1, ..AntSlot::default() }
}

fn offscreen(ant_px: u32) -> Option<Offscreen> {
    match Offscreen::new(SC as u64, arena(), ant_px) {
        Ok(o) => {
            eprintln!("render test on {}", o.adapter);
            Some(o)
        }
        Err(why) => {
            eprintln!("render test unavailable: {why}");
            None
        }
    }
}

fn non_background(rgba: &[u8]) -> usize {
    rgba.chunks(4).filter(|p| p[..3] != BACKGROUND[..3]).count()
}

fn pixel(rgba: &[u8], x: usize, y: usize) -> [u8; 3] {
    let i = (y * 256 + x) * 4;
    [rgba[i], rgba[i + 1], rgba[i + 2]]
}

// @spec NC-ZOO-ANTS-VIEW-008, NC-ZOO-ANTS-VIEW-004
#[test]
fn an_offscreen_frame_draws_each_alive_ant_as_a_small_square() {
    for ant_px in [1u32, 2, 4] {
        let Some(mut o) = offscreen(ant_px) else { return };
        // K ants on a lattice: 2 × ant_px apart and ant_px inside the edges.
        let mut ants = Vec::new();
        let step = 2 * ant_px as i32 + 3;
        let mut i = 1;
        for gy in 0..8 {
            for gx in 0..8 {
                let st = [state::IDLE, state::FORAGE, state::CARRY, state::FIGHT, state::DEAD][(gx + gy) as usize % 5];
                ants.push((i, at((gx & 1) as u32, st, 10 + gx * step, 10 + gy * step)));
                i += 7;
            }
        }
        let k = ants.len();
        let f = frame(&ants);
        let img = o.render(&f, &f, 1.0);
        let n = non_background(&img);
        let lo = k * (ant_px as usize - 1).pow(2);
        let hi = k * (ant_px as usize + 1).pow(2);
        assert!((lo..=hi).contains(&n), "ant_px {ant_px}: {n} pixels for {k} ants, bound [{lo}, {hi}]");
        let empty = frame(&[]);
        assert_eq!(non_background(&o.render(&empty, &empty, 1.0)), 0, "every slot EMPTY draws nothing");
    }
}

// @spec NC-ZOO-ANTS-VIEW-006, NC-ZOO-ANTS-VIEW-003
#[test]
fn colours_follow_colony_and_state() {
    let Some(mut o) = offscreen(4) else { return };
    let cases = [
        (0, state::IDLE, [0xd9, 0x40, 0x40]),
        (0, state::FORAGE, [0xd9, 0x40, 0x40]),
        (0, state::CARRY, [0xf0, 0xa0, 0x30]),
        (0, state::FIGHT, [0xff, 0x80, 0x80]),
        (0, state::DEAD, [0x50, 0x50, 0x50]),
        (1, state::IDLE, [0x40, 0x70, 0xe0]),
        (1, state::FORAGE, [0x40, 0x70, 0xe0]),
        (1, state::CARRY, [0x30, 0xc0, 0xe0]),
        (1, state::FIGHT, [0x80, 0xa0, 0xff]),
        (1, state::DEAD, [0x50, 0x50, 0x50]),
    ];
    let ants: Vec<(usize, AntSlot)> = cases.iter().enumerate().map(|(k, (c, st, _))| (1 + 50 * k, at(*c, *st, 20 + 20 * k as i32, 100))).collect();
    let f = frame(&ants);
    let img = o.render(&f, &f, 1.0);
    for (k, (_, _, rgb)) in cases.iter().enumerate() {
        assert_eq!(pixel(&img, 20 + 20 * k, 100), *rgb, "case {k}");
    }
    assert_eq!(pixel(&img, 5, 5), [0x10, 0x10, 0x14], "background #101014");
    assert!(SHADER.contains("struct Ant {\n    pos_x: u32, pos_y: u32, vel_x: u32, vel_y: u32,\n    colony_and_state: u32, health: u32, pheromone_timer: u32, rng_state: u32,\n    home_x: u32, home_y: u32, rage: u32, swarm_bias: u32,\n    r0: u32, r1: u32, r2: u32, r3: u32,\n};"));
    assert!(SHADER.contains("bitcast<i32>(a.pos_x)") && SHADER.contains("a.colony_and_state & 3u") && SHADER.contains("(a.colony_and_state >> 2u) & 0x3Fu"));
}

// @spec NC-ZOO-ANTS-VIEW-005, NC-ZOO-ANTS-VIEW-002
#[test]
fn ants_are_interpolated_between_the_two_newest_frames() {
    let Some(mut o) = offscreen(2) else { return };
    let prev = frame(&[(1, at(0, state::FORAGE, 40, 40)), (3, at(1, state::FORAGE, 200, 40))]);
    let curr = frame(&[(1, at(0, state::FORAGE, 140, 40)), (2, at(0, state::CARRY, 60, 200)), (3, at(1, state::FORAGE, 200, 40))]);
    let red = [0xd9, 0x40, 0x40];
    let img = o.render(&prev, &curr, 0.0);
    assert_eq!(pixel(&img, 40, 40), red, "alpha 0: the previous position");
    assert_eq!(pixel(&img, 60, 200), [0xf0, 0xa0, 0x30], "spawned this tick: the current position");
    let img = o.render(&prev, &curr, 0.5);
    assert_eq!(pixel(&img, 90, 40), red, "alpha 0.5: half way");
    assert_eq!(pixel(&img, 40, 40), [0x10, 0x10, 0x14]);
    let img = o.render(&prev, &curr, 1.0);
    assert_eq!(pixel(&img, 140, 40), red);
    // alpha = clamp((now − t_curr) / tick_period, 0, 1).
    assert_eq!(render::alpha(1_000, 1_000, 50), 0.0);
    assert_eq!(render::alpha(1_025, 1_000, 50), 0.5);
    assert_eq!(render::alpha(9_000, 1_000, 50), 1.0);
    assert_eq!(render::alpha(900, 1_000, 50), 0.0);
}

// @spec NC-ZOO-ANTS-VIEW-007
#[test]
fn an_adapter_without_vertex_storage_or_binding_size_is_refused() {
    let sc = 200_704u64;
    let good = Caps { vertex_storage: true, max_storage_buffers_per_vertex_stage: 8, max_storage_buffer_binding_size: sc * 64 };
    assert!(render::check_caps(&good, sc).is_ok());
    let e = render::check_caps(&Caps { vertex_storage: false, ..good }, sc).unwrap_err();
    assert!(e.contains("VERTEX_STORAGE"), "{e}");
    let e = render::check_caps(&Caps { max_storage_buffers_per_vertex_stage: 1, ..good }, sc).unwrap_err();
    assert!(e.contains("max_storage_buffers_per_shader_stage"), "{e}");
    let e = render::check_caps(&Caps { max_storage_buffer_binding_size: sc * 64 - 1, ..good }, sc).unwrap_err();
    assert!(e.contains("max_storage_buffer_binding_size"), "{e}");
    let _ = consts();
}

// @spec NC-ZOO-ANTS-DVR-003
#[test]
fn a_dvr_still_goes_into_both_storage_buffers_so_every_alpha_draws_it_alone() {
    let Some(mut o) = offscreen(2) else { return };
    // Two live frames in flight, then the DVR entry under the cursor.
    let prev = frame(&[(1, at(0, state::FORAGE, 40, 40)), (3, at(1, state::FORAGE, 220, 220))]);
    let curr = frame(&[(1, at(0, state::FORAGE, 140, 40)), (3, at(1, state::FORAGE, 220, 220))]);
    let still = frame(&[(1, at(0, state::FORAGE, 90, 200)), (2, at(1, state::CARRY, 200, 120))]);
    let want = o.render(&still, &still, 1.0);
    assert_eq!(pixel(&want, 90, 200), [0xd9, 0x40, 0x40]);
    assert_eq!(pixel(&want, 200, 120), [0x30, 0xc0, 0xe0]);
    for alpha in [0.0, 0.5, 1.0] {
        let img = o.render_still(&prev, &curr, &still, alpha);
        assert!(img == want, "alpha {alpha}: the still alone, at its own positions, in state_prev and state_curr");
    }
}
