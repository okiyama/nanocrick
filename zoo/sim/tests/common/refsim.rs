#![allow(dead_code)]
//! An independent, deliberately naive reference of `tick(t)` written from `zoo-design.md`
//! section 3.3 to 3.5, used as a differential oracle by the tests. It shares no code with
//! `nc_zoo::sim` or `nc_zoo::rules` (only the unchanged `isqrt` and `iatan2` and the plain
//! constants, which `pins.rs` pins against the design values).
//!
//! Readings the design text leaves open (listed in the Phase 5 report):
//! - the scan starts at position `i mod 27` (`i mod 2197`) of the 27 (2197) block positions in
//!   ascending cell-index order, positions outside the grid being skipped as they are reached,
//!   and within a cell at the `(i mod count)`-th entry, `count` being the cell's list length (the
//!   scanning entity itself included when it is a member of the grid);
//! - every term is truncated as the design spells it, then the terms are summed before the single
//!   clamp (`DV_MAX` for birds and predators, `DV_MAX_BUG` for bugs);
//! - `breeze(t, p) / 2` for a bug halves each component with truncation toward zero.
use nc_abi::EntityState;
use nc_zoo::consts::*;
use nc_zoo::rules::{iatan2, isqrt};

pub fn r_ground(x: i64, y: i64) -> i64 {
    let q = (x * x + y * y) >> 16;
    if q >= 1 << 30 {
        0
    } else {
        H_HILL - (H_HILL * q) / (1 << 30)
    }
}

/// `round(1024 * sin(2 pi k / 256))` computed with f64 (tests only).
pub fn r_sin_table() -> [i64; 256] {
    let mut t = [0i64; 256];
    for (k, v) in t.iter_mut().enumerate() {
        *v = (1024.0 * (2.0 * std::f64::consts::PI * k as f64 / 256.0).sin()).round() as i64;
    }
    t
}
pub fn r_sin(u: u64) -> i64 {
    static T: std::sync::OnceLock<[i64; 256]> = std::sync::OnceLock::new();
    T.get_or_init(r_sin_table)[(u % 256) as usize]
}

pub fn r_tri(t: u64, p: u64) -> i64 {
    let u = (t * 1024 / p) % 1024;
    if u < 512 {
        2 * u as i64
    } else {
        2048 - 2 * u as i64
    }
}
pub fn r_k_coh(t: u64) -> i64 {
    3 + (9 * r_tri(t, 2999)) / 1024
}
pub fn r_k_sep(t: u64) -> i64 {
    40 + (88 * r_tri(t, 4201)) / 1024
}
pub fn r_k_ali(t: u64) -> i64 {
    32 + (96 * r_tri(t, 5399)) / 1024
}

/// The gust level, `512 ..= 1536` over 1024.
pub fn r_gust(t: u64) -> i64 {
    512 + r_tri(t, 9001)
}

/// The breeze of `zoo-design.md` 3.5 at position `p` and tick `t`, written from the text: the
/// shear field's phase is the position in units of 2^16 um plus the drift `t * 256 / P`; the
/// product with the gust level is formed before the one division by 2^20.
pub fn r_breeze(t: u64, p: [i64; 3]) -> [i64; 3] {
    let (ux, uy) = ((p[0] + W) / 65536, (p[1] + W) / 65536);
    let drift = |period: u64| (t * 256 / period) as i64;
    let at = |idx: i64| r_sin(idx.rem_euclid(256) as u64);
    let g = r_gust(t);
    [
        40 * g * at(2 * uy + drift(1201)) / (1 << 20),
        40 * g * at(2 * ux + 64 + drift(1601)) / (1 << 20),
        20 * g * at(ux + uy + drift(2003)) / (1 << 20),
    ]
}

/// The home term: the horizontal pull toward the summit axis beyond `radius`.
pub fn r_home(p: [i64; 3], radius: i64) -> [i64; 3] {
    let r2 = (p[0] as i128).pow(2) + (p[1] as i128).pow(2);
    let home = radius as i128;
    if r2 <= home * home {
        return [0; 3];
    }
    let r = isqrt(r2 as i64) as i128;
    let axis = |a: i64| ((((-(a as i128)) * (r - home)) / r) * 8 / 65536) as i64;
    [axis(p[0]), axis(p[1]), 0]
}

/// The speed control relaxing toward `cruise` mm/s (gain 24 over 1024).
pub fn r_speed(v: [i64; 3], cruise: i64) -> [i64; 3] {
    let s = isqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2]) as i128;
    if s == 0 {
        return [0; 3];
    }
    v.map(|c| ((((c as i128) * (cruise as i128 - s)) / s) * 24 / 1024) as i64)
}

/// The lift term, vertical only: `(48 sigma) / cruise - 48`.
pub fn r_lift(v: [i64; 3], cruise: i64) -> i64 {
    let s = isqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2]);
    (48 * s) / cruise - 48
}

/// `wander_raw(k, i, A)` of the design: three values in `[-A, A]` from one SplitMix64 step.
pub fn r_wander_raw(k: u64, i: u32, a: i64) -> [i64; 3] {
    let h = nc_datagen::splitmix64_once((k << 32) ^ i as u64);
    let m = (2 * a + 1) as u64;
    [((h & 0xFFFF) % m) as i64 - a, (((h >> 16) & 0xFFFF) % m) as i64 - a, (((h >> 32) & 0xFFFF) % m) as i64 - a]
}

/// The smooth wander: the knot values `k = t / knot` and `k + 1` blended by `f = t mod knot`.
pub fn r_wander(t: u64, i: u32, a: i64, knot: u64) -> [i64; 3] {
    let (k, f) = (t / knot, (t % knot) as i64);
    let (p, q) = (r_wander_raw(k, i, a), r_wander_raw(k + 1, i, a));
    [0, 1, 2].map(|c| (p[c] * (knot as i64 - f) + q[c] * f) / knot as i64)
}

/// The hawk schedule: the harrier hunts while the triangle wave of period 6007 is at least 768.
pub fn r_hunting(t: u64) -> bool {
    r_tri(t, 6007) >= 768
}

/// The harrier's rim term: the pull toward the circle of radius 12 * 2^20 plus the tangential push.
pub fn r_rim(p: [i64; 3]) -> [i64; 3] {
    let r = isqrt(p[0] * p[0] + p[1] * p[1]);
    if r == 0 {
        return [0; 3];
    }
    let ring = 12i64 << 20;
    [((p[0] * (ring - r)) / r) * 8 / 65536 + (-p[1] * 30) / r, ((p[1] * (ring - r)) / r) * 8 / 65536 + (p[0] * 30) / r, 0]
}

pub fn r_clamp_speed(v: [i64; 3], vmin: i64, vmax: i64) -> [i64; 3] {
    let s2 = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
    if s2 > vmax * vmax {
        let s = isqrt(s2);
        v.map(|c| c * vmax / s)
    } else if s2 == 0 {
        [vmin, 0, 0]
    } else if s2 < vmin * vmin {
        let s = isqrt(s2);
        v.map(|c| c * vmin / s)
    } else {
        v
    }
}

fn alive(e: &EntityState) -> bool {
    e.state_flags & ALIVE != 0
}
fn p3(e: &EntityState) -> [i64; 3] {
    [e.pos_x_um as i64, e.pos_y_um as i64, e.pos_z_um as i64]
}
fn v3(e: &EntityState) -> [i64; 3] {
    [e.vel_x_mm_s as i64, e.vel_y_mm_s as i64, e.vel_z_mm_s as i64]
}
fn sub(a: [i64; 3], b: [i64; 3]) -> [i64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn d2(a: [i64; 3], b: [i64; 3]) -> i64 {
    let d = sub(a, b);
    d[0] * d[0] + d[1] * d[1] + d[2] * d[2]
}
fn cell_xy(p: i32) -> i64 {
    (((p as i64) + W) >> 20).clamp(0, 31)
}
fn cell_z(p: i32) -> i64 {
    ((p as i64) >> 20).clamp(0, 15)
}
pub fn cell_index(e: &EntityState) -> usize {
    ((cell_z(e.pos_z_um) * 32 + cell_xy(e.pos_y_um)) * 32 + cell_xy(e.pos_x_um)) as usize
}
fn species(e: &EntityState) -> usize {
    (e.anim_state & 3) as usize
}

/// The scan of `zoo-design.md` section 3.4: the first `cap` entities of `grid` within `lim`
/// (strictly below when `strict`) of entity `i` met over the `(2r+1)^3` block of cells around its
/// cell: positions numbered in ascending cell index, visited from `i mod (2r+1)^3` and wrapping,
/// out-of-grid positions skipped as reached, and within a cell from the `(i mod count)`-th entry,
/// wrapping. The start depends on the entity alone: there is no tick term.
pub fn scan(c: &[EntityState], grid: &[Vec<u32>], i: usize, r: i64, cap: usize, strict: bool, lim: i64) -> Vec<usize> {
    let e = &c[i];
    let (cx, cy, cz) = (cell_xy(e.pos_x_um), cell_xy(e.pos_y_um), cell_z(e.pos_z_um));
    let w = 2 * r + 1;
    let total = w * w * w;
    let start = i as u64 % total as u64;
    let mut hits = Vec::new();
    for q in 0..total as u64 {
        let pidx = ((start + q) % total as u64) as i64;
        let (dz, dy, dx) = (pidx / (w * w) - r, (pidx / w) % w - r, pidx % w - r);
        let (nx, ny, nz) = (cx + dx, cy + dy, cz + dz);
        if !(0..32).contains(&nx) || !(0..32).contains(&ny) || !(0..16).contains(&nz) {
            continue;
        }
        let list = &grid[((nz * 32 + ny) * 32 + nx) as usize];
        let m = list.len();
        if m == 0 {
            continue;
        }
        let s = i % m;
        for k in 0..m {
            let j = list[(s + k) % m] as usize;
            if j == i {
                continue;
            }
            let dd = d2(p3(&c[j]), p3(e));
            if if strict { dd < lim } else { dd <= lim } {
                hits.push(j);
                if hits.len() == cap {
                    return hits;
                }
            }
        }
    }
    hits
}

/// The tree term (already scaled by `K_TREE / 65536`) at `p` from the alive trees `trees`.
pub fn tree_term(c: &[EntityState], trees: &[u32], p: [i64; 3], pcell: (i64, i64)) -> [i64; 3] {
    let mut avoid = [0i64; 3];
    for &k in trees {
        let tr = &c[k as usize];
        if (cell_xy(tr.pos_x_um) - pcell.0).abs() > 3 || (cell_xy(tr.pos_y_um) - pcell.1).abs() > 3 {
            continue;
        }
        let t = p3(tr);
        let dh2 = (p[0] - t[0]).pow(2) + (p[1] - t[1]).pow(2);
        let dd = dh2 + (p[2] - t[2]).pow(2);
        if dd < R_TREE * R_TREE {
            let d = isqrt(dd);
            if d == 0 {
                avoid[0] += R_TREE;
            } else {
                for a in 0..3 {
                    avoid[a] += (p[a] - t[a]) * (R_TREE - d) / d;
                }
            }
        }
        if dh2 < R_TRUNK_AVOID * R_TRUNK_AVOID && p[2] < t[2] {
            let dh = isqrt(dh2);
            if dh == 0 {
                avoid[0] += R_TRUNK_AVOID;
            } else {
                for a in 0..2 {
                    avoid[a] += (p[a] - t[a]) * (R_TRUNK_AVOID - dh) / dh;
                }
            }
        }
    }
    avoid.map(|c| c * K_TREE / 65536)
}

fn wall_term(p: [i64; 3]) -> [i64; 3] {
    let e = W - MARGIN;
    let mut d = [0i64; 3];
    for a in 0..2 {
        if p[a] > e {
            d[a] = (e - p[a]) * K_WALL / 65536;
        } else if p[a] < -e {
            d[a] = (-e - p[a]) * K_WALL / 65536;
        }
    }
    if p[2] > Z_MAX - MARGIN {
        d[2] = ((Z_MAX - MARGIN) - p[2]) * K_WALL / 65536;
    }
    d
}

/// The vertical ground and cruise terms of a bird or predator cruising at altitude `cruise`.
fn ground_cruise(p: [i64; 3], cruise: i64) -> i64 {
    let g = r_ground(p[0], p[1]);
    let mut z = 0;
    if p[2] < g + Z_MARGIN {
        z += ((g + Z_MARGIN) - p[2]) * K_GROUND / 65536;
    }
    z + (cruise - p[2]) * K_CRUISE / 65536
}

/// The vertical ground and cruise terms of a bug: it keeps `Z_BUG` above the ground below it.
fn bug_ground_cruise(p: [i64; 3]) -> i64 {
    let g = r_ground(p[0], p[1]);
    let mut z = 0;
    if p[2] < g + Z_MARGIN_BUG {
        z += ((g + Z_MARGIN_BUG) - p[2]) * K_GROUND / 65536;
    }
    z + ((g + Z_BUG) - p[2]) * K_BUG_CRUISE / 65536
}

fn integrate(e: &mut EntityState, v: [i64; 3]) {
    let mut v = v;
    let mut p = [e.pos_x_um as i64 + v[0] * TICK_MS, e.pos_y_um as i64 + v[1] * TICK_MS, e.pos_z_um as i64 + v[2] * TICK_MS];
    for a in 0..2 {
        if p[a] > W {
            p[a] = W;
            v[a] = -v[a].abs();
        } else if p[a] < -W {
            p[a] = -W;
            v[a] = v[a].abs();
        }
    }
    if p[2] > Z_MAX {
        p[2] = Z_MAX;
        v[2] = -v[2].abs();
    }
    let g = r_ground(p[0], p[1]);
    if p[2] < g {
        p[2] = g;
        v[2] = v[2].abs();
    }
    e.pos_x_um = p[0] as i32;
    e.pos_y_um = p[1] as i32;
    e.pos_z_um = p[2] as i32;
    e.vel_x_mm_s = v[0] as i32;
    e.vel_y_mm_s = v[1] as i32;
    e.vel_z_mm_s = v[2] as i32;
    e.rotation_mrad = iatan2(v[1], v[0]);
}

/// The neighbour sums over `hits` for entity `i`: `(sum_p_same, sum_v_same, n_same, sep)`, where
/// the position and velocity sums run over the hits of the entity's own species and the
/// separation sum (radius `r_sep`) over all hits.
fn neighbour_sums(c: &[EntityState], i: usize, hits: &[usize], r_sep: i64) -> ([i64; 3], [i64; 3], i64, [i64; 3]) {
    let (p, s) = (p3(&c[i]), species(&c[i]));
    let (mut sp, mut sv, mut ns, mut sep) = ([0i64; 3], [0i64; 3], 0i64, [0i64; 3]);
    for &j in hits {
        let pj = p3(&c[j]);
        if species(&c[j]) == s {
            ns += 1;
            for a in 0..3 {
                sp[a] += pj[a];
                sv[a] += v3(&c[j])[a];
            }
        }
        let dd = d2(p, pj);
        if dd < r_sep * r_sep {
            let d = isqrt(dd);
            if d == 0 {
                sep[0] += r_sep;
            } else {
                for a in 0..3 {
                    sep[a] += (p[a] - pj[a]) * (r_sep - d) / d;
                }
            }
        }
    }
    (sp, sv, ns, sep)
}

/// `tick(t)` steps 1 to 4 on `es`; returns the slots of boids despawned by catches, ascending.
pub fn ref_tick(es: &mut [EntityState], t: u64) -> Vec<u32> {
    for e in es.iter_mut() {
        if alive(e) {
            e.state_flags &= !HIT_FLASH;
        }
    }
    let c: Vec<EntityState> = es.to_vec();
    let mut grid: Vec<Vec<u32>> = vec![Vec::new(); 32 * 32 * 16];
    let mut bug_grid: Vec<Vec<u32>> = vec![Vec::new(); 32 * 32 * 16];
    let (mut preds, mut trees) = (Vec::new(), Vec::new());
    for (k, e) in c.iter().enumerate() {
        if !alive(e) {
            continue;
        }
        match e.entity_type {
            BOID => grid[cell_index(e)].push(k as u32),
            BUG => bug_grid[cell_index(e)].push(k as u32),
            PREDATOR => preds.push(k as u32),
            _ => trees.push(k as u32),
        }
    }
    let mood = (r_k_coh(t), r_k_sep(t), r_k_ali(t));
    for i in 0..c.len() {
        let e = &c[i];
        if !alive(e) {
            continue;
        }
        let (p, v) = (p3(e), v3(e));
        let pcell = (cell_xy(e.pos_x_um), cell_xy(e.pos_y_um));
        match e.entity_type {
            BOID => {
                let s = species(e);
                let w = r_wander(t, i as u32, WANDER, KNOT);
                let hits = scan(&c, &grid, i, 1, K_NBR, false, CELL * CELL);
                let (sp, sv, ns, sep) = neighbour_sums(&c, i, &hits, R_SEP);
                let mut dv = [0i64; 3];
                if ns > 0 {
                    for a in 0..3 {
                        dv[a] += (sp[a] / ns - p[a]) * mood.0 / 65536;
                        dv[a] += (sv[a] / ns - v[a]) * mood.2 / 1024;
                    }
                }
                let mut flee = [0i64; 3];
                for &q in &preds {
                    let dd = d2(p, p3(&c[q as usize]));
                    if dd < R_FLEE * R_FLEE {
                        let d = isqrt(dd);
                        for a in 0..3 {
                            flee[a] += (p[a] - p3(&c[q as usize])[a]) * (R_FLEE - d) / R_FLEE;
                        }
                    }
                }
                let (breeze, speed) = (r_breeze(t, p), r_speed(v, V_CRUISE_S[s]));
                let tree = tree_term(&c, &trees, p, pcell);
                let gc = ground_cruise(p, Z_CRUISE_S[s]);
                let wall = wall_term(p);
                let home = r_home(p, R_HOME);
                let lift = r_lift(v, V_CRUISE_S[s]);
                let mut nv = [0i64; 3];
                for a in 0..3 {
                    let mut sum = dv[a] + sep[a] * mood.1 / 65536 + flee[a] * K_FLEE / 65536 + tree[a] + breeze[a] + home[a] + speed[a] + wall[a] + w[a];
                    if a == 2 {
                        sum += gc + lift;
                    }
                    nv[a] = v[a] + sum.clamp(-DV_MAX, DV_MAX);
                }
                integrate(&mut es[i], r_clamp_speed(nv, V_MIN, V_MAX));
            }
            BUG => {
                let s = species(e);
                let w = r_wander(t, i as u32, WANDER_BUG, KNOT_BUG);
                let hits = scan(&c, &bug_grid, i, 1, K_NBR, false, CELL * CELL);
                let (sp, _, ns, sep) = neighbour_sums(&c, i, &hits, R_SEP_BUG);
                let mut dv = [0i64; 3];
                if ns > 0 {
                    for a in 0..3 {
                        dv[a] += (sp[a] / ns - p[a]) * K_COH_BUG / 65536;
                    }
                }
                let breeze = r_breeze(t, p);
                let tree = tree_term(&c, &trees, p, pcell);
                let wall = wall_term(p);
                let home = r_home(p, R_HOME_BUG);
                let speed = r_speed(v, V_BUG_S[s]);
                let mut nv = [0i64; 3];
                for a in 0..3 {
                    let mut sum = dv[a] + sep[a] * K_SEP_BUG / 65536 + tree[a] + breeze[a] / 2 + home[a] + speed[a] + wall[a] + w[a];
                    if a == 2 {
                        sum += bug_ground_cruise(p);
                    }
                    nv[a] = v[a] + sum.clamp(-DV_MAX_BUG, DV_MAX_BUG);
                }
                integrate(&mut es[i], r_clamp_speed(nv, VB_MIN, VB_MAX));
            }
            PREDATOR => {
                let w = r_wander(t, i as u32, WANDER, KNOT);
                let harrier = species(e) == 1;
                let hunts = !harrier || r_hunting(t);
                let tree = tree_term(&c, &trees, p, pcell);
                let gc = ground_cruise(p, Z_CRUISE);
                let wall = wall_term(p);
                let (mut dv, home) = ([0i64; 3], if hunts { r_home(p, R_HOME) } else { r_rim(p) });
                if hunts {
                    let hits = scan(&c, &grid, i, 6, K_PREY, true, R_HUNT * R_HUNT);
                    let n = hits.len() as i64;
                    if n > 0 {
                        let mut sp = [0i64; 3];
                        for &j in &hits {
                            for a in 0..3 {
                                sp[a] += p3(&c[j])[a];
                            }
                        }
                        for a in 0..3 {
                            dv[a] = (sp[a] / n - p[a]) * K_HUNT / 65536;
                        }
                    }
                }
                let mut nv = [0i64; 3];
                for a in 0..3 {
                    let mut sum = dv[a] + tree[a] + home[a] + wall[a] + w[a];
                    if a == 2 {
                        sum += gc;
                    }
                    nv[a] = v[a] + sum.clamp(-DV_MAX, DV_MAX);
                }
                integrate(&mut es[i], r_clamp_speed(nv, VP_MIN, VP_MAX));
            }
            _ => {
                es[i].vel_x_mm_s = 0;
                es[i].vel_y_mm_s = 0;
                es[i].vel_z_mm_s = 0;
            }
        }
    }
    // Catches on the integrated positions: only hunters (anim_state 0) catch.
    let mut dead = Vec::new();
    for i in 0..es.len() {
        if !alive(&es[i]) || es[i].entity_type != BOID {
            continue;
        }
        let mut hit = false;
        for q in 0..es.len() {
            if alive(&es[q]) && es[q].entity_type == PREDATOR && es[q].anim_state == 0 && d2(p3(&es[i]), p3(&es[q])) < R_CATCH * R_CATCH {
                es[i].health = es[i].health.wrapping_sub(1);
                es[i].state_flags |= HIT_FLASH;
                hit = true;
            }
        }
        if hit && es[i].health <= 0 {
            dead.push(i as u32);
        }
    }
    for &k in &dead {
        es[k as usize].state_flags &= !ALIVE;
    }
    dead
}

/// The slot a `SPAWN` writes (zoo-design 4.4), reserved bytes zero.
pub fn r_spawn(et: u16, anim: u16, player: u32, pos: (i32, i32, i32), vel: (i32, i32, i32), health: i32) -> EntityState {
    let mut e: EntityState = nc_abi::bytemuck::Zeroable::zeroed();
    e.pos_x_um = pos.0;
    e.pos_y_um = pos.1;
    e.pos_z_um = pos.2;
    e.vel_x_mm_s = vel.0;
    e.vel_y_mm_s = vel.1;
    e.vel_z_mm_s = vel.2;
    e.rotation_mrad = iatan2(vel.1 as i64, vel.0 as i64);
    e.health = health;
    e.entity_type = et;
    e.anim_state = anim;
    e.state_flags = ALIVE;
    e.owner_player_id = player;
    e
}
