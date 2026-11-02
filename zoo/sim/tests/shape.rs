//! Flock-shape harness (not part of the suite): `TUNE_TICKS=4000 cargo test --test shape -- --ignored --nocapture`.
//! Prints, every `TUNE_EVERY` ticks, the shape statistics of the alive boids after the exhibit's genesis.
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

#[test]
#[ignore = "shape harness"]
fn flock_shape_over_time() {
    let boids = env("TUNE_BOIDS", 4096) as u32;
    let ticks = env("TUNE_TICKS", 4000);
    let every = env("TUNE_EVERY", 100);
    let s = Scenario { seed: env("TUNE_SEED", 7), slot_count: 8192, boids, ticks: 0, checkpoint_every: 40, genesis_only: true };
    let mut sim = Sim::new(s.slot_count).unwrap();
    for r in generate(&s) {
        assert!(!matches!(sim.ingest(&r), Ingest::DeadLettered { .. }));
    }
    let mut enc = Encoder::new();
    let mut prev_com: Option<[f64; 3]> = None;
    let (mut rgs, mut pols, mut cls, mut speeds) = (vec![], vec![], vec![], vec![]);
    println!("{:>6} {:>5} {:>21} {:>6} {:>6} {:>18} {:>5} {:>5} {:>5} {:>3} {:>5}", "tick", "n", "com (m)", "com_v", "rg", "axes (m)", "pol", "speed", "nn", "cl", "big");
    let t0 = sim.current_tick();
    for t in t0..t0 + ticks {
        if (t - t0) % every == 0 {
            let st = stats(&sim);
            let com_v = prev_com.map(|c| ((0..3).map(|a| (st.com[a] - c[a]).powi(2)).sum::<f64>()).sqrt() / (every as f64 * 0.05)).unwrap_or(0.0);
            prev_com = Some(st.com);
            println!(
                "{:>6} {:>5} {:>6.1} {:>6.1} {:>6.1} {:>6.2} {:>6.2} {:>5.2} {:>5.2} {:>5.2} {:>5.2} {:>5.2} {:>5.2} {:>3} {:>5.2}",
                t, st.n, st.com[0], st.com[1], st.com[2], com_v, st.rg, st.axes[0], st.axes[1], st.axes[2], st.pol, st.speed, st.nn, st.clusters, st.largest
            );
            rgs.push(st.rg);
            pols.push(st.pol);
            cls.push(st.clusters as f64);
            speeds.push(st.speed);
        }
        assert_eq!(sim.ingest(&tick_rec(&mut enc, t)), Ingest::Tick);
    }
    let mean = |v: &Vec<f64>| v.iter().sum::<f64>() / v.len() as f64;
    let cv = |v: &Vec<f64>| {
        let m = mean(v);
        (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / v.len() as f64).sqrt() / m
    };
    println!("summary: rg mean {:.2} cv {:.2}; pol mean {:.2} cv {:.2}; clusters mean {:.2} max {:.0}; speed mean {:.2}", mean(&rgs), cv(&rgs), mean(&pols), cv(&pols), mean(&cls), cls.iter().cloned().fold(0.0, f64::max), mean(&speeds));
}
