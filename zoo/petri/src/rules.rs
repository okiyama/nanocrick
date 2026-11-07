//! `PetriRules`: the tick handler (petri-design §4): seed hints, weather, spawn, the cell turns
//! in ascending slot order, and observation (delta frame, headless timelapse and final copy).
use crate::bitmap::{LiveBitmap, SeedHints, Touched};
use crate::colour::picture_into;
use crate::consts::Params;
use crate::controls::Controls;
use crate::frames::Publisher;
use crate::png::{frame_path, write_png, Pixels};
use crate::prng::{byte, draw, SplitMix64};
use crate::slots::{kind, CellSlot, DORMANT};
use nanocrick::prelude::*;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

/// `(dx, dy)` of the eight directions E, NE, N, NW, W, SW, S, SE (§3.1).
pub const DIRS: [(i32, i32); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];

/// The direction index of `(dx, dy)`.
fn dir_of(dx: i32, dy: i32) -> u8 {
    DIRS.iter().position(|&d| d == (dx, dy)).unwrap_or(0) as u8
}

/// `outward(x, y, u)` (§3.1): E or NE when `x >= y`, N or NE otherwise, weighted so the mean
/// step is parallel to `(x, y)`; NE at `(0, 0)`.
pub fn outward(x: u32, y: u32, u: u32) -> u8 {
    if x >= y {
        let (we, wne) = (x - y, y + 1);
        if u % (we + wne) < we {
            0
        } else {
            1
        }
    } else {
        let (wn, wne) = (y - x, x + 1);
        if u % (wn + wne) < wn {
            2
        } else {
            1
        }
    }
}

/// `dist(a, b)`, the colour distance (§3.1).
pub fn dist(a: &[u8; 3], b: &[u8; 3]) -> u32 {
    (0..3).map(|k| u32::from(a[k].abs_diff(b[k]))).sum()
}

fn fertile(c: &CellSlot) -> bool {
    u64::from(c.energy) >= u64::from(c.fertility()) * 16
}

fn mutate(x: u8, b: u8, v: i32) -> u8 {
    (i32::from(x) + i32::from(b) % (2 * v + 1) - v).clamp(0, 255) as u8
}

/// The palette phases (§3.4, §4.3), fixed for a run.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    p1: u64,
    p2: u64,
    ph: [(u64, u64); 3],
}

impl Palette {
    /// The phases of a run of `p`: the first six outputs of a SplitMix64 stream seeded with `seed`.
    pub fn new(p: &Params) -> Palette {
        let (p1, p2) = ((p.cells() / 40).max(1), (p.cells() / 17).max(1));
        let mut s = SplitMix64(p.seed);
        let q: [u64; 6] = std::array::from_fn(|_| s.next());
        Palette { p1, p2, ph: std::array::from_fn(|k| ((q[2 * k] & 0xFFFF_FFFF) % (2 * p1), (q[2 * k + 1] & 0xFFFF_FFFF) % (2 * p2))) }
    }
    /// `color[k]` of the spawn at TICK `t` with `jitter`.
    pub fn colour(&self, t: u64, jitter: [i64; 3]) -> [u8; 3] {
        let tri = |u: u64, per: u64| ((u % (2 * per)) as i64 - per as i64).unsigned_abs();
        std::array::from_fn(|k| {
            let (ph1, ph2) = self.ph[k];
            let a = tri((t % (2 * self.p1) + ph1) % (2 * self.p1), self.p1) * 255 / self.p1;
            let b = tri((t % (2 * self.p2) + ph2) % (2 * self.p2), self.p2) * 255 / self.p2;
            (((a + b) / 2) as i64 + jitter[k]).clamp(0, 255) as u8
        })
    }
}

/// `isqrt(x² + y²)`: the ring of cell `(x, y)` (§4.3).
#[inline]
pub fn ring(x: u32, y: u32) -> u32 {
    (u64::from(x) * u64::from(x) + u64::from(y) * u64::from(y)).isqrt() as u32
}

/// The spawn order and its derived counts (§4.3): every cell sorted by `(ring, slot index)`,
/// the start offset of every ring in that order, an EMPTY bitmap and the per-ring EMPTY counts.
/// All allocated at construction; the counts always equal a scan of the table.
pub struct SpawnFront {
    w: u32,
    order: Vec<u32>,
    ring_start: Vec<u32>,
    ring_empty: Vec<u32>,
    empty: Vec<u64>,
}

impl SpawnFront {
    /// The order of a `w × h` grid, by a counting sort over the rings (slot order within a ring).
    // @spec NC-ZOO-PETRI-SIM-065
    pub fn new(w: u32, h: u32) -> SpawnFront {
        let rings = ring(w - 1, h - 1) as usize + 1;
        let mut ring_start = vec![0u32; rings + 1];
        for y in 0..h {
            for x in 0..w {
                ring_start[ring(x, y) as usize + 1] += 1;
            }
        }
        for r in 0..rings {
            ring_start[r + 1] += ring_start[r];
        }
        let mut fill: Vec<u32> = ring_start[..rings].to_vec();
        let mut order = vec![0u32; w as usize * h as usize];
        for i in 0..w * h {
            let r = ring(i % w, i / w) as usize;
            order[fill[r] as usize] = i;
            fill[r] += 1;
        }
        let cells = w as usize * h as usize;
        SpawnFront { w, order, ring_start, ring_empty: vec![0; rings], empty: vec![0; cells.div_ceil(64)] }
    }
    /// The spawn order (tests).
    pub fn order(&self) -> &[u32] {
        &self.order
    }
    /// The start offset of every ring in the order, then the cell count (tests).
    pub fn ring_starts(&self) -> &[u32] {
        &self.ring_start
    }
    #[inline]
    fn is_empty(&self, i: u32) -> bool {
        self.empty[(i >> 6) as usize] >> (i & 63) & 1 == 1
    }
    /// Records whether cell `i` is EMPTY, keeping its ring's count.
    // @spec NC-ZOO-PETRI-SIM-066
    #[inline]
    fn assign(&mut self, i: u32, empty: bool) {
        if self.is_empty(i) != empty {
            let r = ring(i % self.w, i / self.w) as usize;
            self.empty[(i >> 6) as usize] ^= 1 << (i & 63);
            if empty {
                self.ring_empty[r] += 1;
            } else {
                self.ring_empty[r] -= 1;
            }
        }
    }
    /// Rebuilds the EMPTY bitmap and the counts by a scan of the cells of `region`.
    fn rebuild(&mut self, region: &[u8]) {
        self.empty.fill(0);
        self.ring_empty.fill(0);
        for i in 0..self.order.len() as u32 {
            if region[i as usize * 64] == kind::EMPTY {
                self.assign(i, true);
            }
        }
    }
}

/// What the handler hands out of the pipeline.
#[derive(Default)]
pub struct HandlerOut {
    /// The slot region copied at the end of the final TICK (allocated at construction).
    pub final_copy: Mutex<Vec<u8>>,
    /// The tick id of that copy, once taken.
    pub final_tick: Mutex<Option<u64>>,
    /// Spawns, revivals included, this handler performed.
    pub spawns: AtomicU64,
    /// The PNGs the handler wrote (headless timelapse and `P`), and the write errors.
    pub pngs: Mutex<Vec<PathBuf>>,
    pub png_errors: Mutex<Vec<String>>,
}

/// Options of a handler.
#[derive(Clone, Default)]
pub struct RulesOpts {
    /// Headless `--ticks T`: copy the slot region at the end of TICK `T`.
    pub final_tick: Option<u64>,
    /// Headless `--timelapse-every N` (`0` off): the handler writes the PNG of every TICK whose
    /// id is a multiple of `N` into `<pictures>/frames/`.
    pub timelapse_every: u64,
    /// The run directory for headless PNGs (timelapse and `P`).
    pub pictures: Option<PathBuf>,
    /// Headless `P` requests are served by the handler at the end of the next TICK.
    pub controls: Option<Controls>,
}

/// A per-tick test probe, called at the end of `on_tick` with the tick id, the table and the
/// handler's live bitmap.
pub type Probe = Box<dyn FnMut(u64, &StateTable, &LiveBitmap) + Send>;

/// The cells whose writes owe wakes once all the turn's slot writes are done (§4.5).
#[derive(Default)]
struct Wakes {
    around: [u32; 3],
    n_around: usize,
}

impl Wakes {
    fn around(&mut self, i: u32) {
        self.around[self.n_around] = i;
        self.n_around += 1;
    }
}

/// The dish's tick handler and its pre-allocated scratch.
pub struct PetriRules {
    p: Params,
    w: u32,
    h: u32,
    cells: u64,
    slot_bytes: usize,
    palette: Palette,
    live: LiveBitmap,
    acting: LiveBitmap,
    front: SpawnFront,
    touched: Touched,
    first: bool,
    hints: Arc<SeedHints>,
    frames: Option<Publisher>,
    opts: RulesOpts,
    picture: Vec<u8>,
    last_png: Option<u64>,
    out: Arc<HandlerOut>,
    probe: Option<Probe>,
}

impl PetriRules {
    /// The handler of a run of `p`, with every buffer allocated here, once: live bitmap, acting
    /// set, touched bitmaps and list, the final-tick copy (headless) and the frame buffers (the
    /// `frames` publisher, when an observer exists).
    // @spec NC-ZOO-PETRI-SIM-036
    pub fn new(p: &Params, hints: Arc<SeedHints>, frames: Option<Publisher>, opts: RulesOpts) -> PetriRules {
        let sc = p.slot_count();
        let out = HandlerOut::default();
        if opts.final_tick.is_some() {
            *out.final_copy.lock().unwrap() = vec![0u8; sc as usize * 64];
        }
        let pictures = opts.pictures.is_some() && (opts.timelapse_every > 0 || opts.controls.is_some());
        PetriRules {
            p: *p,
            w: p.w,
            h: p.h,
            cells: p.cells(),
            slot_bytes: sc as usize * 64,
            palette: Palette::new(p),
            live: LiveBitmap::new(sc),
            acting: LiveBitmap::new(sc),
            front: SpawnFront::new(p.w, p.h),
            touched: Touched::new(sc),
            first: true,
            hints,
            frames,
            opts,
            picture: if pictures { vec![0u8; p.cells() as usize * 3] } else { Vec::new() },
            last_png: None,
            out: Arc::new(out),
            probe: None,
        }
    }
    /// Installs a probe called at the end of every `on_tick` (tests).
    pub fn with_probe(mut self, f: impl FnMut(u64, &StateTable, &LiveBitmap) + Send + 'static) -> PetriRules {
        self.probe = Some(Box::new(f));
        self
    }
    /// The handler's outputs.
    pub fn out(&self) -> Arc<HandlerOut> {
        self.out.clone()
    }
    /// The maintained live bitmap.
    pub fn live(&self) -> &LiveBitmap {
        &self.live
    }
    /// The maintained per-ring EMPTY counts, ring `r` at index `r`.
    pub fn ring_empty_counts(&self) -> &[u32] {
        &self.front.ring_empty
    }
    /// The maintained empty bit of cell `i`.
    pub fn is_empty_cell(&self, i: u32) -> bool {
        self.front.is_empty(i)
    }

    #[inline]
    fn xy(&self, i: u32) -> (u32, u32) {
        (i % self.w, i / self.w)
    }
    /// The cell at `(x + k dx, y + k dy)`, if on-grid.
    #[inline]
    fn step(&self, x: u32, y: u32, d: u8, k: i32) -> Option<u32> {
        let (dx, dy) = DIRS[usize::from(d & 7)];
        let (nx, ny) = (x as i32 + k * dx, y as i32 + k * dy);
        (nx >= 0 && ny >= 0 && (nx as u32) < self.w && (ny as u32) < self.h).then(|| ny as u32 * self.w + nx as u32)
    }

    /// Reads slot `i` whole through its `SlotRef`.
    #[inline]
    fn get(t: &StateTable, i: u32) -> CellSlot {
        t.slot(i).with_owned(u64::MAX).load::<CellSlot>()
    }
    /// Writes slot `i` whole through its `SlotRef`, keeps the live bitmap, and touches `i`.
    // @spec NC-ZOO-PETRI-SIM-061, NC-ZOO-PETRI-SIM-006
    #[inline]
    fn put(&mut self, t: &StateTable, i: u32, c: &CellSlot) {
        debug_assert!(u64::from(i) < self.cells, "write of slot {i} beyond W × H");
        t.slot(i).with_owned(u64::MAX).store(c);
        self.live.assign(i, c.is_active());
        self.front.assign(i, c.kind == kind::EMPTY);
        self.touched.touch(i);
    }

    /// Wakes cell `i` when it is LIVE and `DORMANT` (§4.5), reading its current bytes.
    // @spec NC-ZOO-PETRI-SIM-051
    fn wake(&mut self, t: &StateTable, i: u32, tick: u64) {
        let mut c = Self::get(t, i);
        if c.is_dormant() {
            c.age = c.age.saturating_add((tick as u32).wrapping_sub(c.sleep_tick));
            c.flags &= !DORMANT;
            c.sleep_tick = 0;
            self.put(t, i, &c);
        }
    }
    /// The wakes of a write to `w`: `w` itself when it is LIVE and `DORMANT`, and every on-grid
    /// dormant neighbour of `w`.
    fn wake_around(&mut self, t: &StateTable, w: u32, tick: u64) {
        self.wake(t, w, tick);
        let (x, y) = self.xy(w);
        for d in 0..8 {
            if let Some(n) = self.step(x, y, d, 1) {
                self.wake(t, n, tick);
            }
        }
    }
    fn settle(&mut self, t: &StateTable, wk: &Wakes, tick: u64) {
        for k in 0..wk.n_around {
            self.wake_around(t, wk.around[k], tick);
        }
    }

    /// `scan_remains(i, h)`: the first direction of the clockwise scan from `h` whose neighbour
    /// is on-grid and REMAINS, with that neighbour.
    fn scan_remains(&self, t: &StateTable, x: u32, y: u32, h: u8) -> Option<(u8, u32)> {
        (0..8u8).find_map(|s| {
            let d = (h + 8 - s) % 8;
            let j = self.step(x, y, d, 1)?;
            Self::get(t, j).is_remains().then_some((d, j))
        })
    }

    /// A child of `c` (and `partner` for a breed) in direction `d` (§4.4 f).
    // @spec NC-ZOO-PETRI-SIM-024, NC-ZOO-PETRI-SIM-027, NC-ZOO-PETRI-SIM-028
    fn child(c: &CellSlot, partner: Option<&CellSlot>, r: (u32, u32, u32), tick: u64, d: u8, energy: u32) -> CellSlot {
        let (r1, r2, r3) = r;
        let genome: [u8; 8] = std::array::from_fn(|k| match partner {
            Some(t) if (r3 >> (8 + k)) & 1 == 1 => t.genome[k],
            _ => c.genome[k],
        });
        let color: [u8; 3] = std::array::from_fn(|k| match partner {
            Some(t) if (r3 >> (16 + k)) & 1 == 1 => t.color[k],
            _ => c.color[k],
        });
        let mut m = SplitMix64((u64::from(r1) << 32) | u64::from(r3));
        let (m1, m2) = (m.next(), m.next());
        let v = i32::from(c.volatility() / 16);
        let vc = v.max(2);
        CellSlot {
            kind: kind::LIVE,
            color: std::array::from_fn(|k| mutate(color[k], byte(m2, k), vc)),
            energy,
            rng_state: r2 ^ r3 ^ (tick as u32),
            lineage: c.lineage,
            generation: c.generation.saturating_add(1),
            genome: std::array::from_fn(|k| mutate(genome[k], byte(m1, k), v)),
            heading: d,
            ..CellSlot::default()
        }
    }

    /// Step 1: the seed hints (each sets its cell's bit from the table and enters the delta list,
    /// without touching it), or a rebuild on overflow; then the buffer is emptied.
    // @spec NC-ZOO-PETRI-SIM-033, NC-ZOO-PETRI-SIM-035
    fn upkeep(&mut self, t: &StateTable) {
        let region = &t.as_bytes()[..self.slot_bytes];
        if self.first {
            self.first = false;
            self.hints.drain(|_, _| {});
            self.live.rebuild(region, self.cells);
            self.front.rebuild(region);
            return;
        }
        let (live, touched, front, cells) = (&mut self.live, &mut self.touched, &mut self.front, self.cells);
        let mut overflow = false;
        self.hints.drain(|idx, ovf| {
            overflow = ovf;
            if !ovf {
                for &i in idx {
                    if u64::from(i) < cells {
                        let o = i as usize * 64;
                        live.assign(i, region[o] == kind::LIVE && region[o + 33] & DORMANT == 0);
                        front.assign(i, region[o] == kind::EMPTY);
                        touched.list_only(i);
                    }
                }
            }
        });
        if overflow {
            self.live.rebuild(region, self.cells);
            self.front.rebuild(region);
            if let Some(f) = &self.frames {
                f.set_lost();
            }
        }
    }

    /// Step 2 (§4.2): the weather wakes the drawn dormant cells.
    // @spec NC-ZOO-PETRI-SIM-053
    fn weather(&mut self, t: &StateTable, tick: u64) {
        let mut s = SplitMix64(self.p.seed ^ tick ^ 0x5151_5151_5151_5151);
        for _ in 0..self.p.weather {
            let i = (s.next() % self.cells) as u32;
            self.wake(t, i, tick);
        }
    }

    /// Step 3 (§4.3): the spawn into the first EMPTY cell in spawn order (ring, then slot index);
    /// none when no cell is EMPTY. The lowest ring with an EMPTY cell is found from the per-ring
    /// counts, and only that ring's cells are scanned.
    // @spec NC-ZOO-PETRI-SIM-009, NC-ZOO-PETRI-SIM-010, NC-ZOO-PETRI-SIM-048, NC-ZOO-PETRI-SIM-049
    fn spawn(&mut self, t: &StateTable, tick: u64) {
        let Some(k) = self.front.ring_empty.iter().position(|&n| n > 0) else { return };
        let (a, b) = (self.front.ring_start[k] as usize, self.front.ring_start[k + 1] as usize);
        let Some(i) = self.front.order[a..b].iter().copied().find(|&i| self.front.is_empty(i)) else { return };
        let mut s = SplitMix64(self.p.seed ^ tick);
        let (o1, o2, o3) = (s.next(), s.next(), s.next());
        let mut genome: [u8; 8] = std::array::from_fn(|k| byte(o1, k));
        genome[4] = 8 + byte(o1, 4) % 64;
        let jitter: [i64; 3] = std::array::from_fn(|k| i64::from(byte(o2, 3 + k) % 17) - 8);
        let (x, y) = self.xy(i);
        let c = CellSlot {
            kind: kind::LIVE,
            color: self.palette.colour(tick, jitter),
            energy: self.p.spawn_energy,
            rng_state: o3 as u32,
            lineage: tick as u32,
            genome,
            heading: outward(x, y, u32::from(byte(o1, 7))),
            ..CellSlot::default()
        };
        self.put(t, i, &c);
        self.out.spawns.fetch_add(1, Ordering::Relaxed);
        self.wake_around(t, i, tick);
    }

    /// One cell's turn (§4.4). All slot writes of the turn come first, then its wakes.
    // @spec NC-ZOO-PETRI-SIM-011, NC-ZOO-PETRI-SIM-012, NC-ZOO-PETRI-SIM-029, NC-ZOO-PETRI-SIM-052, NC-ZOO-PETRI-SIM-062
    fn turn(&mut self, t: &StateTable, i: u32, tick: u64) {
        let mut c = Self::get(t, i);
        let mut wk = Wakes::default();
        // a. Age and death.
        c.age = c.age.saturating_add(1);
        let moves = c.speed() != 0;
        let drain = 1 + u32::from(c.metabolism()) / 16;
        if c.age >= self.p.longevity || c.energy == 0 || (moves && c.energy <= drain) {
            self.put(t, i, &c.remains());
            wk.around(i);
            self.settle(t, &wk, tick);
            return;
        }
        // b. Draws.
        let r1 = draw(&mut c.rng_state);
        let r2 = draw(&mut c.rng_state);
        let r3 = draw(&mut c.rng_state);
        let r = (r1, r2, r3);
        if !moves {
            self.plant(t, i, c, r, tick, &mut wk);
        } else {
            self.mover(t, i, c, r, tick, drain, &mut wk);
        }
        self.settle(t, &wk, tick);
    }

    /// Step d: a plant (`speed == 0`).
    // @spec NC-ZOO-PETRI-SIM-013, NC-ZOO-PETRI-SIM-014, NC-ZOO-PETRI-SIM-050, NC-ZOO-PETRI-SIM-064
    fn plant(&mut self, t: &StateTable, i: u32, mut c: CellSlot, r: (u32, u32, u32), tick: u64, wk: &mut Wakes) {
        let (x, y) = self.xy(i);
        c.energy = (u64::from(c.energy) + u64::from(self.p.photosynthesis)).min(u64::from(self.p.energy_cap)) as u32;
        if fertile(&c) {
            match self.scan_remains(t, x, y, c.heading) {
                Some((d, j)) if c.energy / 2 > 0 => {
                    let ce = c.energy / 2;
                    let child = Self::child(&c, None, r, tick, d, ce);
                    c.energy -= ce;
                    self.put(t, j, &child);
                    wk.around(j);
                }
                Some(_) => {}
                None => {}
            }
            // The dormancy check: the same scan, after the split.
            if fertile(&c) && self.scan_remains(t, x, y, c.heading).is_none() {
                c.flags |= DORMANT;
                c.sleep_tick = tick as u32;
            }
        }
        self.put(t, i, &c);
    }

    /// Step e: a mover (`speed != 0`).
    // @spec NC-ZOO-PETRI-SIM-015, NC-ZOO-PETRI-SIM-016, NC-ZOO-PETRI-SIM-017, NC-ZOO-PETRI-SIM-018, NC-ZOO-PETRI-SIM-019, NC-ZOO-PETRI-SIM-020, NC-ZOO-PETRI-SIM-021, NC-ZOO-PETRI-SIM-022, NC-ZOO-PETRI-SIM-023, NC-ZOO-PETRI-SIM-025, NC-ZOO-PETRI-SIM-026, NC-ZOO-PETRI-SIM-054, NC-ZOO-PETRI-SIM-055, NC-ZOO-PETRI-SIM-063
    #[allow(clippy::too_many_arguments)]
    fn mover(&mut self, t: &StateTable, i: u32, mut c: CellSlot, r: (u32, u32, u32), tick: u64, drain: u32, wk: &mut Wakes) {
        let (r1, r2, r3) = r;
        let (x, y) = self.xy(i);
        c.energy -= drain;
        let (speed, drift) = (c.speed(), c.drift());
        // Heading.
        if r1 & 0xFF < u32::from(drift) {
            c.heading = outward(x, y, r1 >> 8);
        } else if r2 & 0xFF < u32::from(c.wobble()) {
            c.heading = if (r2 >> 8) & 1 == 1 { (c.heading + 1) % 8 } else { (c.heading + 7) % 8 };
        }
        // Step.
        if r3 & 0xFF >= u32::from(speed) {
            self.put(t, i, &c);
            return;
        }
        let h = c.heading & 7;
        // Wall.
        let Some(j) = self.step(x, y, h, 1) else {
            let (dx, dy) = DIRS[usize::from(h)];
            let nx = if (x as i32 + dx) < 0 || (x as i32 + dx) >= self.w as i32 { -dx } else { dx };
            let ny = if (y as i32 + dy) < 0 || (y as i32 + dy) >= self.h as i32 { -dy } else { dy };
            c.heading = dir_of(nx, ny);
            self.put(t, i, &c);
            return;
        };
        let mut tg = Self::get(t, j);
        let cap = u64::from(self.p.energy_cap);
        if tg.kind == kind::EMPTY {
            // Move.
            self.put(t, j, &c);
            self.put(t, i, &CellSlot::default());
            wk.around(i);
            wk.around(j);
            return;
        }
        if tg.is_remains() {
            if tg.energy > 0 {
                // Eat: the corpse becomes a bone.
                c.energy = (u64::from(c.energy) + u64::from(tg.energy) * u64::from(c.greed()) / 256).min(cap) as u32;
                c.last_meal = tick as u32;
                tg.energy = 0;
                self.put(t, j, &tg);
                self.put(t, i, &c);
                wk.around(j);
                return;
            }
            let ce = c.energy / 2;
            if fertile(&c) && ce > 0 {
                // Split onto a bone.
                let child = Self::child(&c, None, r, tick, h, ce);
                c.energy -= ce;
                self.put(t, j, &child);
                self.put(t, i, &c);
                wk.around(j);
                return;
            }
            match self.step(x, y, h, 2).filter(|&b| Self::get(t, b).kind == kind::EMPTY) {
                Some(b) => {
                    // Push.
                    self.put(t, b, &tg);
                    self.put(t, j, &c);
                    self.put(t, i, &CellSlot::default());
                    wk.around(i);
                    wk.around(j);
                    wk.around(b);
                }
                None => {
                    // Swap.
                    self.put(t, j, &c);
                    self.put(t, i, &tg);
                    wk.around(i);
                    wk.around(j);
                }
            }
            return;
        }
        // A LIVE target.
        {
            let kin = dist(&c.color, &tg.color) <= u32::from(c.kinship());
            if kin {
                if fertile(&c) && fertile(&tg) {
                    let ce = (u64::from(c.fertility()) * 8 + u64::from(tg.fertility()) * 8).min(cap) as u32;
                    if let Some((d, k)) = self.scan_remains(t, x, y, h).filter(|_| ce > 0) {
                        // Breed.
                        let child = Self::child(&c, Some(&tg), r, tick, d, ce);
                        c.energy -= u32::from(c.fertility()) * 8;
                        tg.energy -= u32::from(tg.fertility()) * 8;
                        self.put(t, k, &child);
                        self.put(t, j, &tg);
                        wk.around(k);
                        wk.around(j);
                    }
                }
            } else if tg.energy < c.energy || (tg.speed() == 0 && tg.is_dormant()) {
                // Kill: a weaker stranger, or a dormant stranger plant.
                self.put(t, j, &tg.remains());
                wk.around(j);
            } else if tg.speed() == 0 {
                // Graze.
                let gain = (u64::from(tg.energy) * u64::from(c.greed()) / 256) as u32;
                c.energy = (u64::from(c.energy) + u64::from(gain)).min(cap) as u32;
                tg.energy -= gain;
                c.last_meal = tick as u32;
                self.put(t, j, &tg);
                wk.around(j);
            }
        }
        self.put(t, i, &c);
    }

    /// Step 5 in headless mode: the timelapse PNG at a multiple of `N`, and a `P` request.
    // @spec NC-ZOO-PETRI-VIEW-025, NC-ZOO-PETRI-VIEW-028
    fn headless_pictures(&mut self, t: &StateTable, tick: u64) {
        let Some(dir) = self.opts.pictures.clone() else { return };
        let lapse = self.opts.timelapse_every > 0 && tick.is_multiple_of(self.opts.timelapse_every);
        let asked = self.opts.controls.as_ref().is_some_and(|c| c.take_png_request());
        if !(lapse || asked) || self.last_png == Some(tick) {
            return;
        }
        self.last_png = Some(tick);
        picture_into(&t.as_bytes()[..self.slot_bytes], self.w, self.h, &mut self.picture);
        let path = frame_path(&dir, tick);
        match write_png(&path, self.w, self.h, &self.picture, Pixels::Rgb) {
            Ok(()) => self.out.pngs.lock().unwrap_or_else(|e| e.into_inner()).push(path),
            Err(e) => self.out.png_errors.lock().unwrap_or_else(|e| e.into_inner()).push(format!("{}: {e}", path.display())),
        }
    }
}

impl TickHandler for PetriRules {
    /// The tick composition of §4.1: seed hints, weather, spawn, the turns in ascending slot
    /// order over the acting set, then observation.
    // @spec NC-ZOO-PETRI-SIM-007, NC-ZOO-PETRI-SIM-008, NC-ZOO-PETRI-SIM-032, NC-ZOO-PETRI-VIEW-001, NC-ZOO-PETRI-VIEW-002, NC-ZOO-PETRI-VIEW-003, NC-ZOO-PETRI-VIEW-005, NC-ZOO-PETRI-VIEW-015
    fn on_tick(&mut self, tick_id: u64, _timestamp_ns: u64, state: &StateTable) {
        // 0, 1. First call or seed hints; 2. weather; 3. spawn.
        self.upkeep(state);
        self.weather(state, tick_id);
        self.spawn(state, tick_id);
        // 4. Turns, ascending over the acting set.
        self.acting.copy_from(&self.live);
        let mut cursor = 0usize;
        while let Some(i) = self.acting.pop_lowest(&mut cursor) {
            if self.touched.contains(i) {
                continue;
            }
            let o = i as usize * 64;
            let b = state.as_bytes();
            if b[o] == kind::LIVE && b[o + 33] & DORMANT == 0 {
                self.turn(state, i, tick_id);
            }
        }
        // 5. Observe.
        if let Some(f) = self.frames.as_mut() {
            f.publish_tick(tick_id, &state.as_bytes()[..self.slot_bytes], self.touched.list());
        }
        if self.frames.is_none() {
            self.headless_pictures(state, tick_id);
        }
        if self.opts.final_tick == Some(tick_id) {
            self.out.final_copy.lock().unwrap_or_else(|e| e.into_inner()).copy_from_slice(&state.as_bytes()[..self.slot_bytes]);
            *self.out.final_tick.lock().unwrap_or_else(|e| e.into_inner()) = Some(tick_id);
        }
        if let Some(p) = self.probe.as_mut() {
            p(tick_id, state, &self.live);
        }
        self.touched.reset();
    }
}
