//! Flock statistics: the Rust analog of the module's `nz_flock_stats` (NC-ZOO-ABI-001, NC-ZOO-ABI-005).
mod common;
use common::refsim::r_spawn;
use common::*;
use nc_abi::bytemuck;
use nc_zoo::consts::*;
use nc_zoo::sim::Sim;

/// `[n, c_x, c_y, c_z, r]` from the definition, independently: truncating means, 128-bit sum of squares.
fn oracle(boids: &[[i64; 3]]) -> [i32; 5] {
    let n = boids.len() as i128;
    if n == 0 {
        return [0; 5];
    }
    let c: Vec<i128> = (0..3).map(|a| boids.iter().map(|p| p[a] as i128).sum::<i128>() / n).collect();
    let sq: i128 = boids.iter().map(|p| (0..3).map(|a| (p[a] as i128 - c[a]).pow(2)).sum::<i128>()).sum();
    let mean = (sq / n) as u128;
    let mut r = (mean as f64).sqrt() as u128;
    while r * r > mean {
        r -= 1;
    }
    while (r + 1) * (r + 1) <= mean {
        r += 1;
    }
    [n as i32, c[0] as i32, c[1] as i32, c[2] as i32, r as i32]
}

// @spec NC-ZOO-ABI-005, NC-ZOO-ABI-001
#[test]
fn flock_stats_is_all_zero_without_boids_and_counts_only_alive_boids() {
    let mut w = World::new(128);
    assert_eq!(w.sim.flock_stats(ALL), [0; 5], "empty table");
    // A hunter, a harrier, a bug, a tree and a dead boid are not part of the flock.
    w.spawn(B, PREDATOR, (1_000_000, 2_000_000, 3_000_000), (0, 0, 0), 1);
    w.spawn_a(B + 8, PREDATOR, 1, (1_000_000, 2_000_000, 3_000_000), (0, 0, 0), 1);
    w.spawn_a(B + 9, BUG, 2, (4_000_000, 4_000_000, 4_000_000), (0, 0, 0), 1);
    w.spawn(0, TREE, (5_000_000, 5_000_000, 5_000_000), (0, 0, 0), 1);
    w.spawn(B + 1, BOID, (9_000_000, 9_000_000, 9_000_000), (0, 0, 0), 1);
    w.put(Cmd::despawn(B + 1));
    for species in [0, 1, 2, 3, 4, ALL] {
        assert_eq!(w.sim.flock_stats(species), [0; 5], "no alive boid, species filter {species}");
    }
    // Three boids with negative coordinates: the centroid truncates toward zero (a floor would give y = -1).
    w.spawn(B + 2, BOID, (-1, -1, 0), (0, 0, 0), 1);
    w.spawn(B + 3, BOID, (-2, 0, 0), (0, 0, 0), 1);
    w.spawn(B + 4, BOID, (0, 0, 1), (0, 0, 0), 1);
    // Sum (-3, -1, 1) / 3 -> centroid (-1, 0, 0); deviations (0,-1,0), (-1,0,0), (1,0,1): squares 1 + 1 + 2 = 4, 4 / 3 = 1, isqrt = 1.
    assert_eq!(w.sim.flock_stats(ALL), [3, -1, 0, 0, 1]);
    assert_eq!(w.sim.flock_stats(ALL), oracle(&[[-1, -1, 0], [-2, 0, 0], [0, 0, 1]]));
    // The five values are the stored order n, c_x, c_y, c_z, r.
    w.put(Cmd::despawn(B + 3));
    w.put(Cmd::despawn(B + 4));
    assert_eq!(w.sim.flock_stats(ALL), [1, -1, -1, 0, 0], "one boid: its own position, zero spread");
}

// @spec NC-ZOO-ABI-005
#[test]
fn flock_stats_matches_the_definition_on_a_random_flock() {
    let w = World::new(1024);
    let mut rng = nc_datagen::SplitMix64::new(0x5354_4154);
    let mut ps = Vec::new();
    for k in 0..700u32 {
        let p = [(rng.next() % (2 * W as u64 + 1)) as i64 - W, (rng.next() % (2 * W as u64 + 1)) as i64 - W, (rng.next() % (Z_MAX as u64 + 1)) as i64];
        ps.push(p);
        let e = r_spawn(BOID, 0, 1, (p[0] as i32, p[1] as i32, p[2] as i32), (0, 0, 0), 1);
        w.sim.state_table().write_slot(B + k, bytemuck::bytes_of(&e).try_into().unwrap());
    }
    assert_eq!(w.sim.flock_stats(ALL), oracle(&ps));
}

/// `species >= 4` means "all boids".
const ALL: u32 = 4;

// @spec NC-ZOO-ABI-005, NC-ZOO-ABI-001
#[test]
fn flock_stats_filters_by_species_up_to_3_and_counts_every_boid_above_it_never_bugs_or_predators() {
    let w = World::new(1024);
    let mut rng = nc_datagen::SplitMix64::new(0x5350_4543);
    let mut by_species: [Vec<[i64; 3]>; 4] = Default::default();
    let mut all = Vec::new();
    let put = |k: u32, et: u16, s: u16, p: [i64; 3]| {
        let e = r_spawn(et, s, 1, (p[0] as i32, p[1] as i32, p[2] as i32), (0, 0, 0), 1);
        w.sim.state_table().write_slot(k, bytemuck::bytes_of(&e).try_into().unwrap());
    };
    let pt = |rng: &mut nc_datagen::SplitMix64| [(rng.next() % (2 * W as u64 + 1)) as i64 - W, (rng.next() % (2 * W as u64 + 1)) as i64 - W, (rng.next() % (Z_MAX as u64 + 1)) as i64];
    for k in 0..600u32 {
        let (p, s) = (pt(&mut rng), (rng.next() % 4) as u16);
        put(B + k, BOID, s, p);
        by_species[s as usize].push(p);
        all.push(p);
    }
    // Bugs of every species and predators of both are scattered through the table: never counted.
    for k in 0..200u32 {
        put(B + 600 + k, BUG, (k % 4) as u16, pt(&mut rng));
    }
    for k in 0..20u32 {
        put(B + 800 + k, PREDATOR, (k % 2) as u16, pt(&mut rng));
    }
    put(5, TREE, 3, pt(&mut rng));
    for s in 0..4u32 {
        assert!(by_species[s as usize].len() > 100, "species {s} is well represented");
        assert_eq!(w.sim.flock_stats(s), oracle(&by_species[s as usize]), "species {s}");
    }
    for filter in [4u32, 5, 7, 100, u32::MAX] {
        assert_eq!(w.sim.flock_stats(filter), oracle(&all), "filter {filter} means all boids");
    }
    assert_eq!(w.sim.flock_stats(ALL)[0], 600, "bugs and predators are not counted");
    // The first value is the count and agrees with the per-species counts.
    assert_eq!((0..4).map(|s| w.sim.flock_stats(s)[0]).sum::<i32>(), 600);
}

// @spec NC-ZOO-ABI-005
#[test]
fn flock_stats_sums_squares_in_128_bit_arithmetic() {
    // 32,704 boids alternating between two opposite corners: the sum of squares is about 2.7e19,
    // beyond both i64 and u64. Centroid (0, 0, Z_MAX / 2); every deviation (W, W, Z_MAX / 2):
    // mean 2^48 + 2^48 + 2^46 = 9 * 2^46, root 3 * 2^23.
    let slots = 32_768u32;
    let w = World::new(slots);
    let mut ps = Vec::new();
    for k in B..slots {
        let corner = k % 2 == 0;
        let p = if corner { [W, W, Z_MAX] } else { [-W, -W, 0] };
        ps.push(p);
        let e = r_spawn(BOID, 0, 1, (p[0] as i32, p[1] as i32, p[2] as i32), (0, 0, 0), 1);
        w.sim.state_table().write_slot(k, bytemuck::bytes_of(&e).try_into().unwrap());
    }
    let want = [(slots - B) as i32, 0, 0, (Z_MAX / 2) as i32, 3 << 23];
    assert_eq!(oracle(&ps), want, "the oracle itself");
    assert_eq!(w.sim.flock_stats(ALL), want);
    let _: &Sim = &w.sim;
}
