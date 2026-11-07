//! The neighbour grid: a spatial hash over the alive ants of `prev` (ants-design §4.5).
use crate::slots::AntSlot;

/// `d2(a, b)` in `i64`.
#[inline]
pub fn d2(ax: i32, ay: i32, bx: i32, by: i32) -> i64 {
    let dx = i64::from(ax) - i64::from(bx);
    let dy = i64::from(ay) - i64::from(by);
    dx * dx + dy * dy
}

/// One grid entry: what the neighbour queries test, copied from `prev` in bucket order so a
/// query scans memory sequentially.
#[derive(Clone, Copy, Default)]
struct Cand {
    x: i32,
    y: i32,
    idx: u32,
}

/// Spatial hash buffers, allocated once for a slot count.
// @spec NC-ZOO-ANTS-SIM-018
pub struct Grid {
    mask: u32,
    /// `G + 1` entries: bucket `b` spans `items[start[b] .. start[b + 1]]`.
    start: Vec<u32>,
    items: Vec<u32>,
    cands: Vec<Cand>,
    bucket_of: Vec<u32>,
    cell: i64,
    max_cx: i64,
    max_cy: i64,
}

#[inline]
fn bucket(cx: i64, cy: i64, mask: u32) -> u32 {
    ((cx as u32).wrapping_mul(0x9E37_79B1) ^ (cy as u32).wrapping_mul(0x85EB_CA77)) & mask
}

impl Grid {
    /// Buffers for `slot_count` slots: `G = slot_count.next_power_of_two()` buckets.
    pub fn new(slot_count: usize) -> Grid {
        let g = slot_count.next_power_of_two();
        Grid { mask: (g - 1) as u32, start: vec![0; g + 1], items: vec![0; slot_count], cands: vec![Cand::default(); slot_count], bucket_of: vec![0; slot_count], cell: 1, max_cx: 0, max_cy: 0 }
    }

    /// Rebuilds the grid over the alive ants of `prev` (slots `1..`) with cell size `cell_mm`
    /// over an arena of `w × h`; allocates nothing.
    pub fn rebuild(&mut self, prev: &[AntSlot], cell_mm: u32, w: i32, h: i32) {
        self.rebuild_where(prev, cell_mm, w, h, |_| true)
    }

    /// `rebuild` over the alive ants for which `keep` holds: a query then only scans candidates
    /// that can satisfy its predicate, which changes its speed and never its answer.
    pub fn rebuild_where(&mut self, prev: &[AntSlot], cell_mm: u32, w: i32, h: i32, keep: impl Fn(&AntSlot) -> bool) {
        let c = i64::from(cell_mm.max(1));
        self.cell = c;
        self.max_cx = (i64::from(w) - 1).max(0) / c;
        self.max_cy = (i64::from(h) - 1).max(0) / c;
        let g = self.start.len() - 1;
        self.start.fill(0);
        let mut total = 0u32;
        for (i, a) in prev.iter().enumerate().skip(1) {
            if a.alive() && keep(a) {
                let b = bucket(i64::from(a.pos_x_mm) / c, i64::from(a.pos_y_mm) / c, self.mask);
                self.bucket_of[i] = b;
                self.start[b as usize] += 1;
                total += 1;
            }
        }
        // Inclusive prefix: start[b] = end of bucket b.
        let mut acc = 0u32;
        for s in self.start[..g].iter_mut() {
            acc += *s;
            *s = acc;
        }
        self.start[g] = total;
        // Descending fill keeps each bucket in ascending slot order; start[b] ends at its beginning.
        for i in (1..prev.len()).rev() {
            if prev[i].alive() && keep(&prev[i]) {
                let b = self.bucket_of[i] as usize;
                self.start[b] -= 1;
                let k = self.start[b] as usize;
                self.items[k] = i as u32;
                let a = &prev[i];
                self.cands[k] = Cand { x: a.pos_x_mm, y: a.pos_y_mm, idx: i as u32 };
            }
        }
    }

    /// The nearest entry of the grid other than slot `except` (`0` = none excluded) with
    /// `d2 <= r^2`, ties to the lower slot index; `0` when none. With the grid built over the
    /// candidates of a query (`rebuild_where`), this is that query's answer.
    #[inline]
    pub fn nearest_except(&self, px: i32, py: i32, r: u32, except: u32) -> u32 {
        self.scan(px, py, r, |c| c.idx != except)
    }

    #[inline]
    fn scan(&self, px: i32, py: i32, r: u32, pred: impl Fn(&Cand) -> bool) -> u32 {
        let c = self.cell;
        let r2 = i64::from(r) * i64::from(r);
        let (pcx, pcy) = (i64::from(px) / c, i64::from(py) / c);
        let mut best = 0u32;
        let mut best_d = i64::MAX;
        for cy in pcy - 1..=pcy + 1 {
            if cy < 0 || cy > self.max_cy {
                continue;
            }
            for cx in pcx - 1..=pcx + 1 {
                if cx < 0 || cx > self.max_cx {
                    continue;
                }
                let b = bucket(cx, cy, self.mask) as usize;
                for cand in &self.cands[self.start[b] as usize..self.start[b + 1] as usize] {
                    if !pred(cand) {
                        continue;
                    }
                    let d = d2(px, py, cand.x, cand.y);
                    if d <= r2 && (d < best_d || (d == best_d && cand.idx < best)) {
                        best = cand.idx;
                        best_d = d;
                    }
                }
            }
        }
        best
    }

    /// The alive candidate `c` with `pred(c)` and `d2(p, c) <= r^2` of smallest `d2`, ties to
    /// the lower slot index; `0` when none. `r` must not exceed the cell size of `rebuild`.
    #[inline]
    pub fn nearest(&self, prev: &[AntSlot], px: i32, py: i32, r: u32, mut pred: impl FnMut(u32, &AntSlot) -> bool) -> u32 {
        let c = self.cell;
        let r2 = i64::from(r) * i64::from(r);
        let (pcx, pcy) = (i64::from(px) / c, i64::from(py) / c);
        let mut best = 0u32;
        let mut best_d = i64::MAX;
        for cy in pcy - 1..=pcy + 1 {
            if cy < 0 || cy > self.max_cy {
                continue;
            }
            for cx in pcx - 1..=pcx + 1 {
                if cx < 0 || cx > self.max_cx {
                    continue;
                }
                let b = bucket(cx, cy, self.mask) as usize;
                for &j in &self.items[self.start[b] as usize..self.start[b + 1] as usize] {
                    let a = &prev[j as usize];
                    let d = d2(px, py, a.pos_x_mm, a.pos_y_mm);
                    if d <= r2 && (d < best_d || (d == best_d && j < best)) && pred(j, a) {
                        best = j;
                        best_d = d;
                    }
                }
            }
        }
        best
    }
}

/// The brute-force answer `nearest` must equal (ants-design §4.5).
pub fn nearest_brute(prev: &[AntSlot], px: i32, py: i32, r: u32, mut pred: impl FnMut(u32, &AntSlot) -> bool) -> u32 {
    let r2 = i64::from(r) * i64::from(r);
    let mut best = 0u32;
    let mut best_d = i64::MAX;
    for (j, a) in prev.iter().enumerate().skip(1) {
        if !a.alive() {
            continue;
        }
        let d = d2(px, py, a.pos_x_mm, a.pos_y_mm);
        if d <= r2 && d < best_d && pred(j as u32, a) {
            best = j as u32;
            best_d = d;
        }
    }
    best
}
