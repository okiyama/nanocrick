//! A plain reference implementation of petri-design §4 (a `Vec<bool>` acting set, full scans,
//! no bitmaps, no hints) beside `PetriRules` over random seeds and random `SEED` commands on
//! `64 × 36` grids: the tables agree slot for slot after every tick, the fill theorem holds,
//! the live bitmap equals a full-scan rebuild, and a slot mirror fed with the published frames
//! equals the table (petri-design §8.1).
#![allow(clippy::needless_range_loop)]
mod common;
use common::*;
use nanocrick::{StateTable, TickHandler};
use nc_petri::bitmap::{LiveBitmap, SeedHints};
use nc_petri::command::{seed_is_valid, seed_record, seeded_cell};
use nc_petri::consts::Params;
use nc_petri::frames::{channel, SlotMirror};
use nc_petri::rules::{PetriRules, RulesOpts};
use nc_petri::slots::{kind, CellSlot, DORMANT};
use std::sync::{Arc, Mutex};

const DIRS: [(i32, i32); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];

fn sm(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE5_E4B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn dr(s: &mut u32) -> u32 {
    *s = s.wrapping_add(0x9E37_79B9);
    let mut z = *s;
    z = (z ^ (z >> 16)).wrapping_mul(0x85EB_CA6B);
    z = (z ^ (z >> 13)).wrapping_mul(0xC2B2_AE35);
    z ^ (z >> 16)
}

fn by(o: u64, k: usize) -> u8 {
    (o >> (8 * k)) as u8
}

fn is_remains(c: &CellSlot) -> bool {
    c.kind != kind::EMPTY && c.kind != kind::LIVE
}

fn dormant(c: &CellSlot) -> bool {
    c.kind == kind::LIVE && c.flags & DORMANT != 0
}

fn active(c: &CellSlot) -> bool {
    c.kind == kind::LIVE && c.flags & DORMANT == 0
}

fn fertile(c: &CellSlot) -> bool {
    u64::from(c.energy) >= u64::from(c.genome[3]) * 16
}

struct Oracle {
    p: Params,
    g: Vec<CellSlot>,
    touched: Vec<bool>,
    ph: [(u64, u64); 3],
    /// Bones cleared by runway cells in the current tick.
    cleared: usize,
}

impl Oracle {
    fn new(p: Params) -> Oracle {
        let mut s = p.seed;
        let q: Vec<u64> = (0..6).map(|_| sm(&mut s)).collect();
        let (p1, p2) = ((p.cells() / 40).max(1), (p.cells() / 17).max(1));
        let ph = std::array::from_fn(|k| ((q[2 * k] & 0xFFFF_FFFF) % (2 * p1), (q[2 * k + 1] & 0xFFFF_FFFF) % (2 * p2)));
        Oracle { p, g: vec![CellSlot::default(); p.cells() as usize], touched: vec![false; p.cells() as usize], ph, cleared: 0 }
    }
    fn nb(&self, i: usize, d: usize, k: i32) -> Option<usize> {
        let (w, h) = (self.p.w as i32, self.p.h as i32);
        let (x, y) = ((i as i32) % w, (i as i32) / w);
        let (nx, ny) = (x + k * DIRS[d].0, y + k * DIRS[d].1);
        (nx >= 0 && ny >= 0 && nx < w && ny < h).then_some((ny * w + nx) as usize)
    }
    fn nursery(&self, i: usize) -> bool {
        let w = self.p.w as usize;
        (i % w).max(i / w) < 8
    }
    fn write(&mut self, i: usize, c: CellSlot) {
        self.g[i] = c;
        self.touched[i] = true;
    }
    fn wake(&mut self, i: usize, t: u64) {
        if dormant(&self.g[i]) {
            let mut c = self.g[i];
            c.age = c.age.saturating_add((t as u32).wrapping_sub(c.sleep_tick));
            c.flags = 0;
            c.sleep_tick = 0;
            self.write(i, c);
        }
    }
    fn wakes(&mut self, ws: &[usize], t: u64) {
        for &w in ws {
            self.wake(w, t);
            for d in 0..8 {
                if let Some(n) = self.nb(w, d, 1) {
                    self.wake(n, t);
                }
            }
        }
    }
    fn scan(&self, i: usize, h: u8) -> Option<(u8, usize)> {
        for s in 0..8u8 {
            let d = (h + 8 - s) % 8;
            if let Some(j) = self.nb(i, d as usize, 1) {
                let w = self.p.w as usize;
                if (j % w).max(j / w) >= 32 && is_remains(&self.g[j]) {
                    return Some((d, j));
                }
            }
        }
        None
    }
    fn child(c: &CellSlot, n: Option<&CellSlot>, r: (u32, u32, u32), t: u64, d: u8, e: u32) -> CellSlot {
        let (r1, r2, r3) = r;
        let mut ms = (u64::from(r1) << 32) | u64::from(r3);
        let (m1, m2) = (sm(&mut ms), sm(&mut ms));
        let v = i32::from(c.genome[6] / 16);
        let mu = |x: u8, b: u8, v: i32| (i32::from(x) + i32::from(b) % (2 * v + 1) - v).clamp(0, 255) as u8;
        let mut k = CellSlot { kind: kind::LIVE, energy: e, rng_state: r2 ^ r3 ^ (t as u32), lineage: c.lineage, generation: c.generation.saturating_add(1), heading: d, ..CellSlot::default() };
        for q in 0..8 {
            let src = match n {
                Some(m) if (r3 >> (8 + q)) & 1 == 1 => m.genome[q],
                _ => c.genome[q],
            };
            k.genome[q] = mu(src, by(m1, q), v);
        }
        for q in 0..3 {
            let src = match n {
                Some(m) if (r3 >> (16 + q)) & 1 == 1 => m.color[q],
                _ => c.color[q],
            };
            k.color[q] = mu(src, by(m2, q), v.max(2));
        }
        k
    }
    fn tick(&mut self, t: u64) {
        self.touched.iter_mut().for_each(|b| *b = false);
        self.cleared = 0;
        let cells = self.p.cells();
        let mut s = self.p.seed ^ t ^ 0x5151_5151_5151_5151;
        for _ in 0..self.p.weather {
            let i = (sm(&mut s) % cells) as usize;
            self.wake(i, t);
        }
        // Spawn.
        let w = self.p.w as usize;
        let ns: Vec<usize> = (0..8).flat_map(|y| (0..8).map(move |x| y * w + x)).collect();
        let pick = ns.iter().copied().find(|&i| self.g[i].kind == kind::EMPTY).or_else(|| ns.iter().copied().find(|&i| is_remains(&self.g[i])));
        if let Some(i) = pick {
            let mut st = self.p.seed ^ t;
            let (o1, o2, o3) = (sm(&mut st), sm(&mut st), sm(&mut st));
            let mut genome: [u8; 8] = std::array::from_fn(|k| by(o1, k));
            genome[4] = 8 + by(o1, 4) % 64;
            let (p1, p2) = ((cells / 40).max(1), (cells / 17).max(1));
            let tri = |u: u64, per: u64| ((u % (2 * per)) as i64 - per as i64).unsigned_abs();
            let color = std::array::from_fn(|k| {
                let j = i64::from(by(o2, 3 + k) % 17) - 8;
                let a = tri((t % (2 * p1) + self.ph[k].0) % (2 * p1), p1) * 255 / p1;
                let b = tri((t % (2 * p2) + self.ph[k].1) % (2 * p2), p2) * 255 / p2;
                (((a + b) / 2) as i64 + j).clamp(0, 255) as u8
            });
            self.write(i, CellSlot { kind: kind::LIVE, color, energy: self.p.spawn_energy, rng_state: o3 as u32, lineage: t as u32, genome, heading: 1, ..CellSlot::default() });
            self.wakes(&[i], t);
        }
        let acting: Vec<bool> = self.g.iter().map(active).collect();
        for i in 0..cells as usize {
            if acting[i] && !self.touched[i] && active(&self.g[i]) {
                self.turn(i, t);
            }
        }
    }
    fn turn(&mut self, i: usize, t: u64) {
        let w = self.p.w as usize;
        let (x, y) = ((i % w) as u32, (i / w) as u32);
        let nur = { let w = self.p.w as usize; (i % w).max(i / w) < 32 }; // the runway
        let mut c = self.g[i];
        c.age = c.age.saturating_add(1);
        let moves = nur || c.genome[0] != 0;
        let drain = 1 + u32::from(c.genome[1]) / 16;
        if c.age >= self.p.longevity || c.energy == 0 || (moves && c.energy <= drain) {
            let r = CellSlot { kind: kind::REMAINS, color: c.color, energy: c.energy, lineage: c.lineage, generation: c.generation, ..CellSlot::default() };
            self.write(i, r);
            self.wakes(&[i], t);
            return;
        }
        let r1 = dr(&mut c.rng_state);
        let r2 = dr(&mut c.rng_state);
        let r3 = dr(&mut c.rng_state);
        let cap = u64::from(self.p.energy_cap);
        let mut ws: Vec<usize> = vec![];
        if !moves {
            c.energy = (u64::from(c.energy) + u64::from(self.p.photosynthesis)).min(cap) as u32;
            if fertile(&c) {
                if let Some((d, j)) = self.scan(i, c.heading) {
                    if c.energy / 2 > 0 {
                        let e = c.energy / 2;
                        let k = Self::child(&c, None, (r1, r2, r3), t, d, e);
                        c.energy -= e;
                        self.write(j, k);
                        ws.push(j);
                    }
                }
                if fertile(&c) && self.scan(i, c.heading).is_none() {
                    c.flags |= DORMANT;
                    c.sleep_tick = t as u32;
                }
            }
            self.write(i, c);
            self.wakes(&ws, t);
            return;
        }
        c.energy -= drain;
        let (speed, drift) = if nur { (255u32, 255u32) } else { (u32::from(c.genome[0]), u32::from(c.genome[4])) };
        if r1 & 0xFF < drift {
            let u = r1 >> 8;
            c.heading = if x >= y {
                if u % (x + 1) < x - y {
                    0
                } else {
                    1
                }
            } else if u % (y + 1) < y - x {
                2
            } else {
                1
            };
        } else if !nur && r2 & 0xFF < u32::from(c.genome[5]) {
            c.heading = if (r2 >> 8) & 1 == 1 { (c.heading + 1) % 8 } else { (c.heading + 7) % 8 };
        }
        if r3 & 0xFF >= speed {
            self.write(i, c);
            return;
        }
        let h = c.heading as usize % 8;
        if nur {
            // The runway: move, push, eat, else turn clockwise.
            if let Some(j) = self.nb(i, h, 1) {
                let mut n = self.g[j];
                if n.kind == kind::EMPTY {
                    self.write(j, c);
                    self.write(i, CellSlot::default());
                    self.wakes(&[i, j], t);
                    return;
                }
                if is_remains(&n) && n.energy > 0 {
                    c.energy = (u64::from(c.energy) + u64::from(n.energy) * u64::from(c.genome[2]) / 256).min(cap) as u32;
                    c.last_meal = t as u32;
                    n.energy = 0;
                    self.write(j, n);
                    self.write(i, c);
                    self.wakes(&[j], t);
                    return;
                }
                if is_remains(&n) {
                    if let Some(b) = self.nb(i, h, 2).filter(|&b| self.g[b].kind == kind::EMPTY) {
                        self.write(b, n);
                        self.write(j, c);
                        self.write(i, CellSlot::default());
                        self.wakes(&[i, j, b], t);
                    } else {
                        self.cleared += 1;
                        self.write(j, CellSlot::default());
                        self.write(i, c);
                        self.wakes(&[j], t);
                    }
                    return;
                }
                if n.genome[0] == 0 && dormant(&n) {
                    let r = CellSlot { kind: kind::REMAINS, color: n.color, energy: n.energy, lineage: n.lineage, generation: n.generation, ..CellSlot::default() };
                    self.write(j, r);
                    self.write(i, c);
                    self.wakes(&[j], t);
                    return;
                }
            }
            c.heading = (c.heading + 7) % 8;
            self.write(i, c);
            return;
        }
        let Some(j) = self.nb(i, h, 1) else {
            let (dx, dy) = DIRS[h];
            let ox = x as i32 + dx < 0 || x as i32 + dx >= self.p.w as i32;
            let oy = y as i32 + dy < 0 || y as i32 + dy >= self.p.h as i32;
            let nd = (if ox { -dx } else { dx }, if oy { -dy } else { dy });
            c.heading = DIRS.iter().position(|&q| q == nd).unwrap() as u8;
            self.write(i, c);
            return;
        };
        let mut n = self.g[j];
        if n.kind == kind::EMPTY {
            self.write(j, c);
            self.write(i, CellSlot::default());
            self.wakes(&[i, j], t);
            return;
        }
        if is_remains(&n) {
            if n.energy > 0 {
                c.energy = (u64::from(c.energy) + u64::from(n.energy) * u64::from(c.genome[2]) / 256).min(cap) as u32;
                c.last_meal = t as u32;
                n.energy = 0;
                self.write(j, n);
                self.write(i, c);
                self.wakes(&[j], t);
                return;
            }
            if !nur && fertile(&c) && c.energy / 2 > 0 && { let w = self.p.w as usize; (j % w).max(j / w) >= 32 } {
                let e = c.energy / 2;
                let k = Self::child(&c, None, (r1, r2, r3), t, h as u8, e);
                c.energy -= e;
                self.write(j, k);
                self.write(i, c);
                self.wakes(&[j], t);
                return;
            }
            match self.nb(i, h, 2).filter(|&b| self.g[b].kind == kind::EMPTY) {
                Some(b) => {
                    self.write(b, n);
                    self.write(j, c);
                    self.write(i, CellSlot::default());
                    self.wakes(&[i, j, b], t);
                }
                None => {
                    self.write(j, c);
                    self.write(i, n);
                    self.wakes(&[i, j], t);
                }
            }
            return;
        }
        if !self.nursery(j) {
            let dist: u32 = (0..3).map(|k| u32::from(c.color[k].abs_diff(n.color[k]))).sum();
            if dist <= u32::from(c.genome[7]) {
                let ce = (u64::from(c.genome[3]) * 8 + u64::from(n.genome[3]) * 8).min(cap) as u32;
                if !nur && fertile(&c) && fertile(&n) && ce > 0 {
                    if let Some((d, k)) = self.scan(i, h as u8) {
                        let kid = Self::child(&c, Some(&n), (r1, r2, r3), t, d, ce);
                        c.energy -= u32::from(c.genome[3]) * 8;
                        n.energy -= u32::from(n.genome[3]) * 8;
                        self.write(k, kid);
                        self.write(j, n);
                        ws.push(k);
                        ws.push(j);
                    }
                }
            } else if n.energy < c.energy || (n.genome[0] == 0 && dormant(&n)) {
                let r = CellSlot { kind: kind::REMAINS, color: n.color, energy: n.energy, lineage: n.lineage, generation: n.generation, ..CellSlot::default() };
                self.write(j, r);
                ws.push(j);
            } else if !nur && n.genome[0] == 0 {
                let gain = (u64::from(n.energy) * u64::from(c.genome[2]) / 256) as u32;
                c.energy = (u64::from(c.energy) + u64::from(gain)).min(cap) as u32;
                n.energy -= gain;
                c.last_meal = t as u32;
                self.write(j, n);
                ws.push(j);
            }
        }
        self.write(i, c);
        self.wakes(&ws, t);
    }
}

fn region(t: &StateTable, sc: u64) -> Vec<u8> {
    t.as_bytes()[..sc as usize * 64].to_vec()
}

/// Runs the oracle and `PetriRules` side by side for `ticks` ticks with random seeds; returns
/// nothing, asserting after every tick.
fn compare(seed: u64, ticks: u64, seeds_per_tick: u64, frame_queue: Option<usize>) {
    compare_with(seed, ticks, seeds_per_tick, frame_queue, 2, 400)
}

fn compare_with(seed: u64, ticks: u64, seeds_per_tick: u64, frame_queue: Option<usize>, photosynthesis: u32, longevity: u32) {
    let mut p = params(64, 36);
    p.seed = seed;
    p.weather = 8;
    p.spawn_energy = 3000;
    p.longevity = longevity;
    p.photosynthesis = photosynthesis;
    let sc = p.slot_count();
    let table = StateTable::new(sc);
    let hints = Arc::new(SeedHints::new());
    let (publisher, mut observer) = match frame_queue {
        Some(q) => {
            let (a, b) = channel(sc, q);
            (Some(a), Some(b))
        }
        None => (None, None),
    };
    let bitmap: Arc<Mutex<Option<LiveBitmap>>> = Arc::new(Mutex::new(None));
    let bm = bitmap.clone();
    let mut h = PetriRules::new(&p, hints.clone(), publisher, RulesOpts::default()).with_probe(move |_, _, live| {
        *bm.lock().unwrap() = Some(live.clone());
    });
    let mut o = Oracle::new(p);
    let mut rng = seed ^ 0xABCD;
    let mut applied = 0u64;
    let mut mirror = SlotMirror::new(sc);
    let mut prev_nonempty = 0usize;
    let mut fulls = 0;
    for t in 1..=ticks {
        // Viewer seeds between ticks, applied as petri.command would, hinted as the source would.
        for _ in 0..seeds_per_tick {
            let r = sm(&mut rng);
            let cell = (r % (p.cells() + 40)) as u32; // a few beyond W × H: rejected
            let rec = seed_record(cell, std::array::from_fn(|k| by(sm(&mut rng), k)), [by(r, 2), by(r, 3), by(r, 4)], (r >> 32) as u32);
            hints.push(cell);
            if seed_is_valid(&rec, p.cells()) {
                let k = slot(&table, cell).kind;
                if k == kind::EMPTY || k == kind::REMAINS {
                    if k == kind::EMPTY {
                        applied += 1;
                    }
                    put(&table, cell, &seeded_cell(&rec, p.spawn_energy));
                    o.g[cell as usize] = seeded_cell(&rec, p.spawn_energy);
                }
            }
        }
        h.on_tick(t, 0, &table);
        o.tick(t);
        let got = region(&table, sc);
        for i in 0..p.cells() as usize {
            let s: CellSlot = bytemuck::pod_read_unaligned(&got[i * 64..i * 64 + 64]);
            assert_eq!(s, o.g[i], "seed {seed} tick {t} cell {i}");
        }
        assert!(got[p.cells() as usize * 64..].iter().all(|&b| b == 0), "padding stays zero");
        // @spec NC-ZOO-PETRI-SIM-030, NC-ZOO-PETRI-SIM-031
        let nonempty = o.g.iter().filter(|c| c.kind != kind::EMPTY).count();
        assert!(nonempty as u64 <= t + applied, "fill theorem: {nonempty} > {t} + {applied}");
        assert!(nonempty + o.cleared >= prev_nonempty, "the non-empty count falls only by bones runway cells cleared");
        prev_nonempty = nonempty;
        // @spec NC-ZOO-PETRI-SIM-032
        let live = bitmap.lock().unwrap().take().unwrap();
        let mut rebuilt = LiveBitmap::new(sc);
        rebuilt.rebuild(&got, p.cells());
        assert_eq!(live, rebuilt, "the live bitmap equals a full-scan rebuild after tick {t}");
        if let Some(obs) = observer.as_mut() {
            while obs
                .with_next(|f| {
                    if f.kind == nc_petri::frames::FrameKind::Full {
                        fulls += 1;
                    }
                    mirror.apply(f);
                })
                .is_some()
            {}
            if obs.last_tick() == Some(t) {
                assert!(mirror.bytes == got, "seed {seed}: the mirror equals the table after tick {t}");
            }
        }
    }
    let count = |f: &dyn Fn(&CellSlot) -> bool| o.g.iter().filter(|c| f(c)).count();
    let (l, r, d) = (count(&active), count(&is_remains), count(&dormant));
    eprintln!("seed {seed}: active {l} remains {r} dormant {d} non-empty {prev_nonempty}");
    assert!(l > 0 && r > 0, "a run with life and death");
    let _ = fulls;
}

#[test]
fn petri_rules_agree_with_the_oracle_without_seeds() {
    for seed in [1u64, 2, 3] {
        compare(seed, 400, 0, None);
    }
}

#[test]
fn petri_rules_agree_with_the_oracle_over_a_long_run_with_plants_and_dormancy() {
    compare_with(5, 2500, 1, Some(64), 40, 5000);
}

#[test]
fn petri_rules_agree_with_the_oracle_with_random_seed_commands() {
    for seed in [11u64, 12] {
        compare(seed, 300, 3, None);
    }
}

// @spec NC-ZOO-PETRI-VIEW-001, NC-ZOO-PETRI-VIEW-006
#[test]
fn a_mirror_fed_every_published_frame_equals_the_table_after_every_tick() {
    compare(21, 300, 2, Some(1024));
}

// @spec NC-ZOO-PETRI-VIEW-003, NC-ZOO-PETRI-VIEW-004, NC-ZOO-PETRI-VIEW-005
#[test]
fn with_a_queue_bound_of_one_the_stream_loses_resyncs_and_the_mirror_recovers() {
    // The observer drains after every tick, so with bound 1 every tick publishes; force loss by
    // letting two ticks run between drains.
    let mut p = params(64, 36);
    p.weather = 8;
    let sc = p.slot_count();
    let table = StateTable::new(sc);
    let (pubr, mut obs) = channel(sc, 1);
    let mut h = PetriRules::new(&p, Arc::new(SeedHints::new()), Some(pubr), RulesOpts::default());
    let mut mirror = SlotMirror::new(sc);
    let mut lost_seen = false;
    let mut history = vec![vec![]];
    let mut checked = 0;
    for t in 1..=200u64 {
        h.on_tick(t, 0, &table);
        history.push(region(&table, sc));
        if t % 3 == 2 {
            continue; // let frames pile up: the next one fails to be queued
        }
        lost_seen |= obs.state() == nc_petri::frames::StreamState::Lost;
        let mut applied = false;
        while obs.with_next(|f| mirror.apply(f)).is_some() {
            applied = true;
        }
        if applied {
            let lt = obs.last_tick().unwrap() as usize;
            assert!(mirror.bytes == history[lt], "mirror after the frame of tick {lt}");
            checked += 1;
        }
    }
    assert!(lost_seen, "the bound of one loses frames");
    assert!(checked > 10, "FULL frames resynchronised the mirror ({checked} checks)");
}
