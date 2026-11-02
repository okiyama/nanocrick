//! Flock-shape harness (not part of the suite): `TUNE_TICKS=4000 cargo test --test shape -- --ignored --nocapture`.
//! Prints, every `TUNE_EVERY` ticks, the shape statistics of the alive boids after the exhibit's genesis
//! (`TUNE_BOIDS` birds, `TUNE_BUGS` bugs and the harrier, seed `TUNE_SEED`), and the smoothness of their
//! motion pooled over every bird-tick since the previous line: the mean and 95th percentile of the per-tick
//! heading change in degrees, the mean relative per-tick velocity change `|v(t) - v(t-1)| / |v(t)|`, the
//! fraction of bird-ticks turning more than 15 degrees, the persistence (the net heading change over a
//! second, 20 ticks, divided by the sum of the twenty per-tick changes, as a ratio of the totals over every
//! bird and tick of the window: 1 is a steady sweep, a small value is jitter), the root-mean-square vertical
//! velocity and the fraction of bird-ticks with `|v_z| > 400 mm/s`. Bird metrics use alive entities of type
//! `BOID` only: bugs, predators and trees are skipped.
mod common;
use common::*;
use nc_zoo::consts::*;
use nc_zoo::encode::Encoder;
use nc_zoo::gen::{generate, Scenario};
use nc_zoo::sim::{Ingest, Sim};
use std::collections::HashMap;

fn env(name: &str, default: u64) -> u64 {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

/// Eigenvalues of a symmetric 3x3 matrix by Jacobi rotations, descending.
fn eig3(mut a: [[f64; 3]; 3]) -> [f64; 3] {
    for _ in 0..50 {
        let (mut p, mut q, mut m) = (0, 1, 0.0);
        for i in 0..3 {
            for j in i + 1..3 {
                if a[i][j].abs() > m {
                    m = a[i][j].abs();
                    p = i;
                    q = j;
                }
            }
        }
        if m < 1e-12 {
            break;
        }
        let th = 0.5 * (2.0 * a[p][q]).atan2(a[q][q] - a[p][p]);
        let (c, s) = (th.cos(), th.sin());
        let mut r = [[0.0; 3]; 3];
        for i in 0..3 {
            r[i][i] = 1.0;
        }
        r[p][p] = c;
        r[q][q] = c;
        r[p][q] = s;
        r[q][p] = -s;
        let mut b = [[0.0; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                b[i][j] = (0..3).map(|k| r[k][i] * a[k][j]).sum();
            }
        }
        for i in 0..3 {
            for j in 0..3 {
                a[i][j] = (0..3).map(|k| b[i][k] * r[k][j]).sum();
            }
        }
    }
    let mut e = [a[0][0], a[1][1], a[2][2]];
    e.sort_by(|x, y| y.partial_cmp(x).unwrap());
    e
}

struct Stats {
    n: usize,
    com: [f64; 3],
    rg: f64,
    axes: [f64; 3],
    pol: f64,
    speed: f64,
    nn: f64,
    clusters: usize,
    largest: f64,
}

fn stats(sim: &Sim) -> Stats {
    let boids: Vec<([f64; 3], [f64; 3])> = sim
        .entities()
        .iter()
        .filter(|e| e.state_flags & ALIVE != 0 && e.entity_type == BOID)
        .map(|e| ([e.pos_x_um as f64 * 1e-6, e.pos_y_um as f64 * 1e-6, e.pos_z_um as f64 * 1e-6], [e.vel_x_mm_s as f64 * 1e-3, e.vel_y_mm_s as f64 * 1e-3, e.vel_z_mm_s as f64 * 1e-3]))
        .collect();
    let n = boids.len();
    let nf = n as f64;
    let mut com = [0.0; 3];
    let mut pol = [0.0; 3];
    let mut speed = 0.0;
    for (p, v) in &boids {
        let s = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-9);
        speed += s;
        for a in 0..3 {
            com[a] += p[a] / nf;
            pol[a] += v[a] / s / nf;
        }
    }
    let mut cov = [[0.0; 3]; 3];
    for (p, _) in &boids {
        for i in 0..3 {
            for j in 0..3 {
                cov[i][j] += (p[i] - com[i]) * (p[j] - com[j]) / nf;
            }
        }
    }
    let e = eig3(cov);
    let rg = (cov[0][0] + cov[1][1] + cov[2][2]).sqrt();
    // 1 m cells: nearest neighbour through the 27 surrounding cells, clusters by 26-connectivity.
    let mut cells: HashMap<(i64, i64, i64), Vec<usize>> = HashMap::new();
    for (k, (p, _)) in boids.iter().enumerate() {
        cells.entry((p[0].floor() as i64, p[1].floor() as i64, p[2].floor() as i64)).or_default().push(k);
    }
    let mut nn = 0.0;
    for (p, _) in &boids {
        let c = (p[0].floor() as i64, p[1].floor() as i64, p[2].floor() as i64);
        let mut best = f64::INFINITY;
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    if let Some(list) = cells.get(&(c.0 + dx, c.1 + dy, c.2 + dz)) {
                        for &j in list {
                            let q = boids[j].0;
                            let d2 = (0..3).map(|a| (p[a] - q[a]) * (p[a] - q[a])).sum::<f64>();
                            if d2 > 0.0 && d2 < best {
                                best = d2;
                            }
                        }
                    }
                }
            }
        }
        nn += if best.is_finite() { best.sqrt() } else { 1.5 } / nf;
    }
    let keys: Vec<(i64, i64, i64)> = cells.keys().copied().collect();
    let index: HashMap<(i64, i64, i64), usize> = keys.iter().enumerate().map(|(i, k)| (*k, i)).collect();
    let mut comp: Vec<usize> = (0..keys.len()).collect();
    fn find(c: &mut Vec<usize>, i: usize) -> usize {
        if c[i] != i {
            let r = find(c, c[i]);
            c[i] = r;
        }
        c[i]
    }
    for (i, k) in keys.iter().enumerate() {
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    if let Some(&j) = index.get(&(k.0 + dx, k.1 + dy, k.2 + dz)) {
                        let (a, b) = (find(&mut comp, i), find(&mut comp, j));
                        comp[a] = b;
                    }
                }
            }
        }
    }
    let mut sizes: HashMap<usize, usize> = HashMap::new();
    for (i, k) in keys.iter().enumerate() {
        let r = find(&mut comp, i);
        *sizes.entry(r).or_default() += cells[k].len();
    }
    let clusters = sizes.values().filter(|&&s| s >= 32).count();
    let largest = *sizes.values().max().unwrap_or(&0) as f64 / nf.max(1.0);
    Stats { n, com, rg, axes: [e[0].sqrt(), e[1].sqrt(), e[2].sqrt()], pol: (pol[0] * pol[0] + pol[1] * pol[1] + pol[2] * pol[2]).sqrt(), speed: speed / nf, nn, clusters, largest }
}

/// Ticks over which the persistence is measured: one second.
const SECOND: usize = 20;

/// Per-bird history for the motion statistics: the last `SECOND + 1` velocities and the last
/// `SECOND` per-tick heading changes, and how many consecutive ticks the bird has been tracked.
#[derive(Clone)]
struct Track {
    vel: [[f64; 3]; SECOND + 1],
    turn: [f64; SECOND],
    sum: f64,
    age: usize,
}

/// The angle between two velocity vectors in degrees.
fn angle(a: &[f64; 3], b: &[f64; 3]) -> f64 {
    let (na, nb) = ((a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt(), (b[0] * b[0] + b[1] * b[1] + b[2] * b[2]).sqrt());
    if na == 0.0 || nb == 0.0 {
        return 0.0;
    }
    ((a[0] * b[0] + a[1] * b[1] + a[2] * b[2]) / (na * nb)).clamp(-1.0, 1.0).acos().to_degrees()
}

/// The motion statistics of one window of ticks, pooled over every bird-tick.
struct Motion {
    mean_turn: f64,
    p95_turn: f64,
    rel_dv: f64,
    over15: f64,
    persistence: f64,
    vz_rms: f64,
    vz_over: f64,
}

/// Per-tick motion statistics of the alive boids, accumulated between two printed lines.
struct Smooth {
    tracks: Vec<Option<Track>>,
    /// Histogram of heading changes in tenths of a degree, `0 ..= 1800`.
    hist: Vec<u64>,
    count: u64,
    over15: u64,
    rel_sum: f64,
    deg_sum: f64,
    net_sum: f64,
    path_sum: f64,
    vz_sq: f64,
    vz_over: u64,
}

impl Smooth {
    fn new(slots: usize) -> Smooth {
        Smooth { tracks: vec![None; slots], hist: vec![0; 1801], count: 0, over15: 0, rel_sum: 0.0, deg_sum: 0.0, net_sum: 0.0, path_sum: 0.0, vz_sq: 0.0, vz_over: 0 }
    }
    /// Takes the velocities of the alive boids after one tick and compares them with the previous ticks'.
    fn observe(&mut self, sim: &Sim) {
        for (k, e) in sim.entities().iter().enumerate() {
            if e.state_flags & ALIVE == 0 || e.entity_type != BOID {
                self.tracks[k] = None;
                continue;
            }
            let v = [e.vel_x_mm_s as f64, e.vel_y_mm_s as f64, e.vel_z_mm_s as f64];
            let tr = self.tracks[k].get_or_insert_with(|| Track { vel: [v; SECOND + 1], turn: [0.0; SECOND], sum: 0.0, age: 0 });
            if tr.age > 0 {
                let prev = tr.vel[SECOND];
                let deg = angle(&prev, &v);
                let dv = ((prev[0] - v[0]).powi(2) + (prev[1] - v[1]).powi(2) + (prev[2] - v[2]).powi(2)).sqrt();
                let nb = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
                self.hist[((deg * 10.0).round() as usize).min(1800)] += 1;
                self.count += 1;
                self.deg_sum += deg;
                self.rel_sum += if nb > 0.0 { dv / nb } else { 0.0 };
                if deg > 15.0 {
                    self.over15 += 1;
                }
                self.vz_sq += v[2] * v[2];
                if v[2].abs() > 400.0 {
                    self.vz_over += 1;
                }
                // The sum of the last SECOND per-tick changes, as a rolling window.
                tr.sum += deg - tr.turn[0];
                tr.turn.rotate_left(1);
                tr.turn[SECOND - 1] = deg;
            }
            tr.vel.rotate_left(1);
            tr.vel[SECOND] = v;
            tr.age += 1;
            if tr.age > SECOND {
                self.net_sum += angle(&tr.vel[0], &tr.vel[SECOND]);
                self.path_sum += tr.sum;
            }
        }
    }
    /// The statistics since the last call, then resets the accumulators (not the tracks).
    fn take(&mut self) -> Motion {
        let n = self.count.max(1) as f64;
        let mut acc = 0u64;
        let mut p95 = 0.0;
        for (i, c) in self.hist.iter().enumerate() {
            acc += c;
            if acc as f64 >= 0.95 * n {
                p95 = i as f64 / 10.0;
                break;
            }
        }
        let out = Motion {
            mean_turn: self.deg_sum / n,
            p95_turn: p95,
            rel_dv: self.rel_sum / n,
            over15: self.over15 as f64 / n,
            persistence: if self.path_sum > 0.0 { self.net_sum / self.path_sum } else { 0.0 },
            vz_rms: (self.vz_sq / n).sqrt() / 1000.0,
            vz_over: self.vz_over as f64 / n,
        };
        self.hist.iter_mut().for_each(|c| *c = 0);
        self.count = 0;
        self.over15 = 0;
        self.rel_sum = 0.0;
        self.deg_sum = 0.0;
        self.net_sum = 0.0;
        self.path_sum = 0.0;
        self.vz_sq = 0.0;
        self.vz_over = 0;
        out
    }
}

#[test]
#[ignore = "shape harness"]
fn flock_shape_over_time() {
    let boids = env("TUNE_BOIDS", 4096) as u32;
    let bugs = env("TUNE_BUGS", 512) as u32;
    let ticks = env("TUNE_TICKS", 4000);
    let every = env("TUNE_EVERY", 100);
    let s = Scenario { seed: env("TUNE_SEED", 7), slot_count: 8192, boids, bugs, ticks: 0, checkpoint_every: 40, genesis_only: true };
    let mut sim = Sim::new(s.slot_count).unwrap();
    for r in generate(&s) {
        assert!(!matches!(sim.ingest(&r), Ingest::DeadLettered { .. }));
    }
    let mut enc = Encoder::new();
    let mut prev_com: Option<[f64; 3]> = None;
    let (mut rgs, mut pols, mut cls, mut speeds, mut nns, mut coms) = (vec![], vec![], vec![], vec![], vec![], vec![]);
    let mut motion: Vec<Motion> = Vec::new();
    println!(
        "seed {} boids {} bugs {} (alive: {} boids, {} bugs, {} predators)",
        s.seed,
        boids,
        bugs,
        sim.alive(BOID),
        sim.alive(BUG),
        sim.alive(PREDATOR)
    );
    println!(
        "{:>6} {:>5} {:>21} {:>6} {:>6} {:>18} {:>5} {:>5} {:>5} {:>3} {:>5} | {:>6} {:>6} {:>6} {:>6} {:>7} {:>6} {:>6}",
        "tick", "n", "com (m)", "com_v", "rg", "axes (m)", "pol", "speed", "nn", "cl", "big", "hd_avg", "hd_p95", "dv_rel", ">15deg", "persist", "vz_rms", ">0.4vz"
    );
    let mut smooth = Smooth::new(s.slot_count as usize);
    smooth.observe(&sim);
    let t0 = sim.current_tick();
    for t in t0..t0 + ticks {
        if (t - t0) % every == 0 {
            let st = stats(&sim);
            let com_v = prev_com.map(|c| ((0..3).map(|a| (st.com[a] - c[a]).powi(2)).sum::<f64>()).sqrt() / (every as f64 * 0.05)).unwrap_or(0.0);
            prev_com = Some(st.com);
            let m = smooth.take();
            println!(
                "{:>6} {:>5} {:>6.1} {:>6.1} {:>6.1} {:>6.2} {:>6.2} {:>5.2} {:>5.2} {:>5.2} {:>5.2} {:>5.2} {:>5.2} {:>3} {:>5.2} | {}",
                t,
                st.n,
                st.com[0],
                st.com[1],
                st.com[2],
                com_v,
                st.rg,
                st.axes[0],
                st.axes[1],
                st.axes[2],
                st.pol,
                st.speed,
                st.nn,
                st.clusters,
                st.largest,
                if t > t0 {
                    format!("{:>6.2} {:>6.1} {:>6.3} {:>5.2}% {:>7.2} {:>6.2} {:>5.1}%", m.mean_turn, m.p95_turn, m.rel_dv, m.over15 * 100.0, m.persistence, m.vz_rms, m.vz_over * 100.0)
                } else {
                    "     -      -      -      -       -      -      -".to_string()
                }
            );
            rgs.push(st.rg);
            pols.push(st.pol);
            cls.push(st.clusters as f64);
            speeds.push(st.speed);
            nns.push(st.nn);
            coms.push((st.com[0] * st.com[0] + st.com[1] * st.com[1]).sqrt());
            if t > t0 {
                motion.push(m);
            }
        }
        assert_eq!(sim.ingest(&tick_rec(&mut enc, t)), Ingest::Tick);
        smooth.observe(&sim);
    }
    let mean = |v: &Vec<f64>| v.iter().sum::<f64>() / v.len().max(1) as f64;
    let max = |v: &Vec<f64>| v.iter().cloned().fold(0.0, f64::max);
    let min = |v: &Vec<f64>| v.iter().cloned().fold(f64::INFINITY, f64::min);
    let cv = |v: &Vec<f64>| {
        let m = mean(v);
        (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / v.len().max(1) as f64).sqrt() / m
    };
    println!("summary: rg mean {:.2} cv {:.2}; pol mean {:.2} cv {:.2}; clusters mean {:.2} max {:.0}; speed mean {:.2}", mean(&rgs), cv(&rgs), mean(&pols), cv(&pols), mean(&cls), cls.iter().cloned().fold(0.0, f64::max), mean(&speeds));
    println!(
        "summary: nn mean {:.3} min {:.3}; rg min {:.2} max {:.2} (spread {:.0}% of the mean); horizontal centroid distance max {:.2} m; groups {:.0}..{:.0}",
        mean(&nns),
        min(&nns),
        min(&rgs),
        max(&rgs),
        100.0 * (max(&rgs) - min(&rgs)) / mean(&rgs),
        max(&coms),
        min(&cls),
        max(&cls)
    );
    let col = |f: &dyn Fn(&Motion) -> f64| motion.iter().map(f).collect::<Vec<f64>>();
    let (hd, p95, rel, fr, per, vz, vzo) = (col(&|m| m.mean_turn), col(&|m| m.p95_turn), col(&|m| m.rel_dv), col(&|m| m.over15), col(&|m| m.persistence), col(&|m| m.vz_rms), col(&|m| m.vz_over));
    println!(
        "summary: heading change per tick: mean of window means {:.2} deg (max {:.2}), p95 mean {:.1} deg (max {:.1}); relative velocity change mean {:.3} (max {:.3}); over 15 deg: mean {:.2}% (max {:.2}%)",
        mean(&hd),
        max(&hd),
        mean(&p95),
        max(&p95),
        mean(&rel),
        max(&rel),
        100.0 * mean(&fr),
        100.0 * max(&fr)
    );
    println!(
        "summary: persistence mean {:.2} (min {:.2}); vertical velocity rms {:.2} m/s (max {:.2}); |v_z| > 0.4 m/s: mean {:.1}% (max {:.1}%)",
        mean(&per),
        min(&per),
        mean(&vz),
        max(&vz),
        100.0 * mean(&vzo),
        100.0 * max(&vzo)
    );
}
