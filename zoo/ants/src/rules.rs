//! `AntRules`: the tick handler that composes the rule stages (ants-design §4).
use crate::consts::{RuleSet, RunConsts};
use crate::dvr::DvrRing;
use crate::frames::Frames;
use crate::grid::{d2, Grid};
use crate::prng::draw;
use crate::slots::{pack_cas, state, AntSlot, WorldSlot, COMBAT_MASK, MOVE_MASK, PHEROMONE_MASK};
use nanocrick::prelude::*;
use std::sync::{Arc, Mutex};

/// One rule stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Steering, targets, the state machine, integration and walls (§4.2).
    Move,
    /// Berserker Rage (§4.3).
    Combat,
    /// PheromoneSwarm (§4.4).
    Pheromone,
}

impl Stage {
    /// The stage's owned slot bytes (§4.1).
    pub fn mask(self) -> u64 {
        match self {
            Stage::Move => MOVE_MASK,
            Stage::Combat => COMBAT_MASK,
            Stage::Pheromone => PHEROMONE_MASK,
        }
    }
}

impl RuleSet {
    /// The stages of the rule set, in order.
    // @spec NC-ZOO-ANTS-SIM-008
    pub fn stages(self) -> &'static [Stage] {
        match self {
            RuleSet::Basic => &[Stage::Move],
            RuleSet::Berserker => &[Stage::Move, Stage::Combat, Stage::Pheromone],
        }
    }
}

/// A per-tick observer of the tick-start copy (tests): called with the tick id and `prev`.
pub type Probe = Box<dyn FnMut(u64, &[AntSlot]) + Send>;

/// The zoo's tick handler: a rule set and its pre-allocated scratch.
pub struct AntRules {
    stages: Vec<Stage>,
    consts: RunConsts,
    slot_count: usize,
    checkpoint_every: u64,
    prev: Vec<AntSlot>,
    /// The alive ants of each colony (the `move` enemy query scans the other colony's).
    by_colony: [Grid; 2],
    /// The alive ants of each colony with an alarm (the `pheromone` query).
    alarmed: [Grid; 2],
    acc: Vec<u64>,
    dvr: Arc<Mutex<DvrRing>>,
    frames: Arc<Frames>,
    probe: Option<Probe>,
}

impl AntRules {
    /// The handler for `rules`, with every buffer allocated here, once.
    // @spec NC-ZOO-ANTS-SIM-019
    pub fn new(rules: RuleSet, consts: RunConsts, slot_count: u64, checkpoint_every: u64, dvr: Arc<Mutex<DvrRing>>, frames: Arc<Frames>) -> AntRules {
        let n = slot_count as usize;
        AntRules {
            stages: rules.stages().to_vec(),
            consts,
            slot_count: n,
            checkpoint_every,
            prev: vec![AntSlot::default(); n],
            by_colony: [Grid::new(n), Grid::new(n)],
            alarmed: [Grid::new(n), Grid::new(n)],
            acc: vec![0; n],
            dvr,
            frames,
            probe: None,
        }
    }
    /// Replaces the stage list (any order of any stages; tests).
    pub fn with_stages(mut self, stages: &[Stage]) -> AntRules {
        self.stages = stages.to_vec();
        self
    }
    /// Installs a probe called after the tick-start copy.
    pub fn with_probe(mut self, f: impl FnMut(u64, &[AntSlot]) + Send + 'static) -> AntRules {
        self.probe = Some(Box::new(f));
        self
    }
}

impl TickHandler for AntRules {
    /// The tick composition of ants-design §4.1: pending DVR load, tick-start copy, grid, stages,
    /// DVR capture at a barrier tick, frame publication. Allocates nothing.
    // @spec NC-ZOO-ANTS-SIM-006, NC-ZOO-ANTS-SIM-007, NC-ZOO-ANTS-SIM-019, NC-ZOO-ANTS-DVR-001, NC-ZOO-ANTS-DVR-004
    fn on_tick(&mut self, tick_id: u64, _timestamp_ns: u64, state: &StateTable) {
        let bytes = self.slot_count * 64;
        // 1. A pending DVR load replaces the live table with a snapshot this handler took.
        {
            let mut ring = self.dvr.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(k) = ring.take_pending_load() {
                state.load(ring.get(k).2);
                ring.truncate_after(k);
            }
        }
        // 2. The tick-start copy.
        bytemuck::cast_slice_mut::<AntSlot, u8>(&mut self.prev).copy_from_slice(&state.as_bytes()[..bytes]);
        if let Some(p) = self.probe.as_mut() {
            p(tick_id, &self.prev);
        }
        let w: WorldSlot = bytemuck::cast(self.prev[0]);
        // 3. The neighbour grids over `prev`: one per colony, and per colony over the alarmed
        // ants when `pheromone` runs. Each holds exactly the candidates of one query.
        let (cell, aw, ah) = (w.sense_radius_mm, self.consts.arena_w_mm, self.consts.arena_h_mm);
        for k in 0..2u32 {
            self.by_colony[k as usize].rebuild_where(&self.prev, cell, aw, ah, |a| a.colony() == k);
        }
        if self.stages.contains(&Stage::Pheromone) {
            for k in 0..2u32 {
                self.alarmed[k as usize].rebuild_where(&self.prev, cell, aw, ah, |a| a.colony() == k && a.pheromone_timer > 0);
            }
        }
        // 4. The stages, each reading only `prev` and writing only under its mask.
        for k in 0..self.stages.len() {
            match self.stages[k] {
                Stage::Move => run_move(&self.prev, &w, &self.by_colony, &self.consts, state),
                Stage::Combat => run_combat(&self.prev, &w, &mut self.acc, state),
                Stage::Pheromone => run_pheromone(&self.prev, &w, &self.alarmed, state),
            }
        }
        // 5. A barrier tick: capture the slot region the CHECKPOINT that follows commits.
        let live = &state.as_bytes()[..bytes];
        if tick_id.is_multiple_of(self.checkpoint_every) {
            let mut ring = self.dvr.lock().unwrap_or_else(|e| e.into_inner());
            ring.capture(tick_id / self.checkpoint_every, tick_id, live);
        }
        // 6. Publish to the renderer.
        self.frames.publish(tick_id, live);
    }
}

/// `toward(dx, dy, s)`: the L∞-normalised vector of length `s` (ants-design §3.1).
#[inline]
pub fn toward(dx: i64, dy: i64, s: i64) -> (i64, i64) {
    let m = dx.abs().max(dy.abs());
    if m == 0 {
        (0, 0)
    } else {
        (dx * s / m, dy * s / m)
    }
}

fn swarm(b: i32) -> (i64, i64) {
    let u = b as u32;
    (i64::from(u as u16 as i16), i64::from((u >> 16) as u16 as i16))
}

/// `move` (ants-design §4.2).
// @spec NC-ZOO-ANTS-SIM-009, NC-ZOO-ANTS-SIM-010, NC-ZOO-ANTS-SIM-011, NC-ZOO-ANTS-SIM-012, NC-ZOO-ANTS-SIM-013
fn run_move(prev: &[AntSlot], w: &WorldSlot, by_colony: &[Grid; 2], c: &RunConsts, table: &StateTable) {
    let max = i64::from(w.max_speed_mm_s);
    let j = w.jitter_mm_s;
    let span = 2 * j + 1;
    let dt = i64::from(w.dt_ms);
    let forage2 = i64::from(w.forage_radius_mm) * i64::from(w.forage_radius_mm);
    let nest2 = i64::from(w.nest_radius_mm) * i64::from(w.nest_radius_mm);
    for (i, p) in prev.iter().enumerate().skip(1) {
        let st = p.state();
        if st == state::EMPTY || st == state::DEAD {
            continue;
        }
        let slot = table.slot(i as u32).with_owned(MOVE_MASK);
        let colony = p.colony();
        if p.health <= 0 {
            slot.set_u32(16, pack_cas(colony, state::DEAD, 0));
            slot.set_i32(8, 0);
            slot.set_i32(12, 0);
            continue;
        }
        let mut rng = p.rng_state;
        let r1 = draw(&mut rng);
        let r2 = draw(&mut rng);
        let jx = i64::from((r1 % span) as i32) - i64::from(j);
        let jy = i64::from((r2 % span) as i32) - i64::from(j);
        let (px, py) = (p.pos_x_mm, p.pos_y_mm);
        let e = by_colony[(1 - (colony & 1)) as usize].nearest_except(px, py, w.sense_radius_mm, 0);
        let (bx, by) = swarm(p.swarm_bias);
        let wander = (i64::from(p.vel_x_mm_s) + jx + bx, i64::from(p.vel_y_mm_s) + jy + by);
        let home = || toward(i64::from(p.home_x_mm) - i64::from(px), i64::from(p.home_y_mm) - i64::from(py), max);
        let (nst, target, (vx, vy)) = if e != 0 {
            let q = &prev[e as usize];
            (state::FIGHT, e, toward(i64::from(q.pos_x_mm) - i64::from(px), i64::from(q.pos_y_mm) - i64::from(py), max))
        } else {
            let dh = d2(px, py, p.home_x_mm, p.home_y_mm);
            match st {
                state::FORAGE if dh >= forage2 => (state::CARRY, 0, home()),
                state::FORAGE => (state::FORAGE, 0, wander),
                state::CARRY if dh <= nest2 => (state::FORAGE, 0, wander),
                state::CARRY => (state::CARRY, 0, home()),
                _ => (state::FORAGE, 0, wander), // IDLE, FIGHT
            }
        };
        let (vx, vy) = (vx.clamp(-max, max) as i32, vy.clamp(-max, max) as i32);
        let wall = |pos: i32, v: i32, extent: i32| -> (i32, i32) {
            let n = i64::from(pos) + i64::from(v) * dt / 1000;
            if n < 0 {
                (0, v.wrapping_neg())
            } else if n > i64::from(extent) - 1 {
                (extent - 1, v.wrapping_neg())
            } else {
                (n as i32, v)
            }
        };
        let (nx, nvx) = wall(px, vx, c.arena_w_mm);
        let (ny, nvy) = wall(py, vy, c.arena_h_mm);
        slot.set_i32(0, nx);
        slot.set_i32(4, ny);
        slot.set_i32(8, nvx);
        slot.set_i32(12, nvy);
        slot.set_u32(16, pack_cas(colony, nst, target));
        slot.set_u32(28, rng);
    }
}

/// `combat`: Berserker Rage (ants-design §4.3).
// @spec NC-ZOO-ANTS-SIM-014, NC-ZOO-ANTS-SIM-015
fn run_combat(prev: &[AntSlot], w: &WorldSlot, acc: &mut [u64], table: &StateTable) {
    acc.fill(0);
    let bite2 = i64::from(w.bite_radius_mm) * i64::from(w.bite_radius_mm);
    for a in prev.iter().skip(1) {
        if a.state() != state::FIGHT || a.health <= 0 {
            continue;
        }
        let t = a.target() as usize;
        if t == 0 || t >= prev.len() {
            continue;
        }
        let v = &prev[t];
        if v.alive() && v.colony() != a.colony() && d2(a.pos_x_mm, a.pos_y_mm, v.pos_x_mm, v.pos_y_mm) <= bite2 {
            acc[t] += u64::from(w.bite_damage) + u64::from(a.rage / w.rage_div);
        }
    }
    for (i, p) in prev.iter().enumerate().skip(1) {
        if p.state() == state::EMPTY {
            continue;
        }
        let slot = table.slot(i as u32).with_owned(COMBAT_MASK);
        let h = i64::from(p.health);
        let dmg = (acc[i].min(h.max(0) as u64)) as i64;
        slot.set_i32(20, (h - dmg) as i32);
        let rage = if p.state() == state::FIGHT { p.rage.saturating_add(1).min(w.rage_max) } else { 0 };
        slot.set_u32(40, rage);
    }
}

/// `pheromone`: PheromoneSwarm (ants-design §4.4).
// @spec NC-ZOO-ANTS-SIM-016, NC-ZOO-ANTS-SIM-017
fn run_pheromone(prev: &[AntSlot], w: &WorldSlot, alarmed: &[Grid; 2], table: &StateTable) {
    let s = i64::from(w.swarm_speed_mm_s);
    for (i, p) in prev.iter().enumerate().skip(1) {
        let st = p.state();
        if st == state::EMPTY {
            continue;
        }
        let slot = table.slot(i as u32).with_owned(PHEROMONE_MASK);
        let timer = if st == state::FIGHT {
            w.pheromone_ticks
        } else {
            p.pheromone_timer.saturating_sub(1)
        };
        slot.set_u32(24, timer);
        let mut bias = 0i32;
        if st == state::FORAGE {
            let colony = p.colony();
            let me = i as u32;
            let a = alarmed[(colony & 1) as usize].nearest_except(p.pos_x_mm, p.pos_y_mm, w.sense_radius_mm, me);
            if a != 0 {
                let q = &prev[a as usize];
                let (bx, by) = toward(i64::from(q.pos_x_mm) - i64::from(p.pos_x_mm), i64::from(q.pos_y_mm) - i64::from(p.pos_y_mm), s);
                bias = ((bx as u16 as u32) | ((by as u16 as u32) << 16)) as i32;
            }
        }
        slot.set_i32(44, bias);
    }
}
