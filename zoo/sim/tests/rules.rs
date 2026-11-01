//! Integer helpers: isqrt, iatan2, wander, the sine table, tri, ground, attractor and the mood
//! gains (zoo-design §3.4 and §3.5).
mod common;
use common::refsim::*;
use nc_datagen::{splitmix64_once, SplitMix64};
use nc_zoo::consts::*;
use nc_zoo::rules::{attractor, ground, iatan2, isqrt, k_ali, k_coh, k_sep, sin1024, tri, wander, SIN};

fn ref_isqrt(n: i64) -> i64 {
    let mut r = (n as f64).sqrt() as i128;
    let n = n as i128;
    while r * r > n {
        r -= 1;
    }
    while (r + 1) * (r + 1) <= n {
        r += 1;
    }
    r as i64
}

/// The formula of zoo-design §3.5, spelled out independently.
fn ref_iatan2(y: i64, x: i64) -> i32 {
    if x == 0 && y == 0 {
        return 0;
    }
    let (ax, ay) = (x.abs(), y.abs());
    let t = (ax.min(ay) * 1024) / ax.max(ay);
    let mut a = (t * 785) / 1024 + (273 * t * (1024 - t)) / 1_048_576;
    if ay > ax {
        a = 1571 - a;
    }
    if x < 0 {
        a = 3142 - a;
    }
    if y < 0 {
        a = -a;
    }
    a as i32
}

// @spec NC-ZOO-SIM-011
#[test]
fn isqrt_is_exact_on_small_values_and_edges() {
    for n in 0..=200_000i64 {
        assert_eq!(isqrt(n), ref_isqrt(n), "isqrt({n})");
    }
    for n in [0i64, 1, 2, 3, 4, 8, 9, 15, 16, 17] {
        assert_eq!(isqrt(n), ref_isqrt(n));
    }
    assert_eq!(isqrt(0), 0);
    assert_eq!(isqrt((1i64 << 62) - 1), (1i64 << 31) - 1);
    for k in 0..62 {
        let p = 1i64 << k;
        for n in [p - 1, p, p + 1] {
            if (0..1i64 << 62).contains(&n) {
                assert_eq!(isqrt(n), ref_isqrt(n), "isqrt({n})");
            }
        }
    }
}

// @spec NC-ZOO-SIM-011
#[test]
fn isqrt_is_exact_around_perfect_squares_and_on_random_values() {
    let mut rng = SplitMix64::new(0x4953_5152_5421);
    for _ in 0..20_000 {
        let s = (rng.next() % ((1u64 << 31) - 1)) as i64 + 1; // 1 ..= 2^31 - 1
        let sq = s * s;
        assert_eq!(isqrt(sq), s, "isqrt({sq})");
        assert_eq!(isqrt(sq - 1), s - 1, "isqrt({})", sq - 1);
        if sq + 1 < 1i64 << 62 {
            assert_eq!(isqrt(sq + 1), s, "isqrt({})", sq + 1);
        }
        let n = (rng.next() & ((1u64 << 62) - 1)) as i64;
        assert_eq!(isqrt(n), ref_isqrt(n), "isqrt({n})");
    }
}

// @spec NC-ZOO-SIM-010
#[test]
fn iatan2_axis_values() {
    assert_eq!(iatan2(0, 0), 0);
    assert_eq!(iatan2(0, 1), 0);
    assert_eq!(iatan2(1, 0), 1571);
    assert_eq!(iatan2(0, -1), 3142);
    assert_eq!(iatan2(-1, 0), -1571);
    assert_eq!(iatan2(1, 1), 785);
    assert_eq!(iatan2(-1, -1), -(3142 - 785));
}

// @spec NC-ZOO-SIM-010
#[test]
fn iatan2_matches_the_design_formula_and_stays_within_8_mrad_of_atan2() {
    let mut rng = SplitMix64::new(0x4154_414E_3221);
    for i in 0..50_000u32 {
        let (x, y) = match i % 4 {
            0 => ((rng.next() as i32) as i64, (rng.next() as i32) as i64),
            1 => ((rng.next() % 15_001) as i64 - 7500, (rng.next() % 15_001) as i64 - 7500),
            2 => ((rng.next() % 41) as i64 - 20, (rng.next() % 41) as i64 - 20),
            _ => ((rng.next() % 2_000_000) as i64 - 1_000_000, (rng.next() % 9) as i64 - 4),
        };
        let a = iatan2(y, x);
        assert!((-3142..=3142).contains(&a), "iatan2({y},{x}) = {a}");
        assert_eq!(a, ref_iatan2(y, x), "iatan2({y},{x})");
        if x != 0 || y != 0 {
            let exact = (y as f64).atan2(x as f64) * 1000.0;
            let mut d = (a as f64 - exact).abs();
            if d > 3000.0 {
                d = (d - 6283.0).abs(); // the +-pi seam on the negative x axis
            }
            assert!(d <= 8.0, "iatan2({y},{x}) = {a}, atan2 = {exact:.1}");
        }
    }
}

// @spec NC-ZOO-SIM-011
#[test]
fn wander_follows_splitmix_of_t_shl_32_xor_i_and_stays_in_range() {
    let mut rng = SplitMix64::new(0x5741_4E44_4552);
    let mut cases: Vec<(u64, u32)> = vec![(0, 0), (0, 1), (1, 0), (u64::MAX, u32::MAX), (1 << 31, 65_535)];
    for _ in 0..20_000 {
        cases.push((rng.next() % 100_000, (rng.next() % 65_536) as u32));
    }
    for (t, i) in cases {
        let h = splitmix64_once((t << 32) ^ i as u64);
        let want = (((h & 0xFFFF) % 301) as i64 - 150, (((h >> 16) & 0xFFFF) % 301) as i64 - 150, (((h >> 32) & 0xFFFF) % 301) as i64 - 150);
        let got = wander(t, i);
        assert_eq!(got, want, "wander({t}, {i})");
        assert!((-150..=150).contains(&got.0) && (-150..=150).contains(&got.1) && (-150..=150).contains(&got.2));
        assert_eq!(wander(t, i), got, "wander must be a pure function");
    }
}

// @spec NC-ZOO-SIM-022
#[test]
fn the_sine_table_is_round_1024_sin_computed_with_f64() {
    for k in 0..256usize {
        let want = (1024.0 * (2.0 * std::f64::consts::PI * k as f64 / 256.0).sin()).round() as i32;
        assert_eq!(SIN[k], want, "SIN[{k}]");
    }
    assert_eq!((SIN[0], SIN[64], SIN[128], SIN[192]), (0, 1024, 0, -1024));
    // sin1024(u) = SIN[u mod 256] for any u >= 0.
    for u in [0u64, 1, 255, 256, 257, 1000, 4096 + 77, u64::MAX] {
        assert_eq!(sin1024(u), SIN[(u % 256) as usize] as i64, "sin1024({u})");
    }
}

// @spec NC-ZOO-SIM-022
#[test]
fn ground_is_zero_outside_the_hill_h_hill_at_the_origin_and_follows_the_formula() {
    assert_eq!(ground(0, 0), H_HILL);
    // The rim: (x^2 + y^2) >> 16 >= 2^30 is flat ground.
    for (x, y) in [(R_HILL, 0), (0, -R_HILL), (-R_HILL, 0), (W, W), (W, 0), (-W, -W), (6_000_000, 6_000_000)] {
        assert_eq!(ground(x, y), 0, "ground({x}, {y})");
    }
    // One micrometer inside the rim the dome is still 1 um high (q = 2^30 - 256).
    assert_eq!(ground(R_HILL - 1, 0), 1);
    // Hand-computed: q = 2^28 -> 2^22 - 2^22 * 2^28 / 2^30 = 3 * 2^20.
    assert_eq!(ground(1 << 22, 0), 3 << 20);
    assert_eq!(ground(0, -(1 << 22)), 3 << 20);
    let mut rng = SplitMix64::new(0x4752_4F55_4E44);
    for _ in 0..20_000 {
        let (x, y) = ((rng.next() % (2 * W as u64 + 1)) as i64 - W, (rng.next() % (2 * W as u64 + 1)) as i64 - W);
        assert_eq!(ground(x, y), r_ground(x, y), "ground({x}, {y})");
        assert!((0..=H_HILL).contains(&ground(x, y)));
        assert_eq!(ground(x, y), ground(-x, -y));
    }
}

// @spec NC-ZOO-SIM-022
#[test]
fn ground_is_non_increasing_along_every_radius() {
    for (dx, dy) in [(1i64, 0i64), (0, 1), (1, 1), (3, 4), (-5, 2), (-1, -1), (7, -3)] {
        let norm = ((dx * dx + dy * dy) as f64).sqrt();
        let mut last = i64::MAX;
        let step = 4096.0;
        for k in 0..=(((W as f64) * 1.5) / step) as i64 {
            let r = k as f64 * step;
            let (x, y) = ((r * dx as f64 / norm) as i64, (r * dy as f64 / norm) as i64);
            let g = ground(x, y);
            assert!(g <= last, "ground rises along ({dx}, {dy}) at r = {r}: {last} -> {g}");
            last = g;
        }
        assert_eq!(last, 0);
    }
}

// @spec NC-ZOO-SIM-021
#[test]
fn tri_is_the_integer_triangle_wave_of_range_0_to_1024() {
    // P = 1024: u = t. Rising 2u, falling 2048 - 2u, periodic.
    for (t, want) in [(0u64, 0i64), (1, 2), (255, 510), (511, 1022), (512, 1024), (513, 1022), (767, 514), (1023, 2), (1024, 0), (1024 + 512, 1024)] {
        assert_eq!(tri(t, 1024), want, "tri({t}, 1024)");
    }
    // The three mood periods and an arbitrary one: shape, range, and the truncating u.
    for p in [P_COH, P_SEP, P_ALI, 3, 1000, 4096] {
        let (mut lo, mut hi) = (i64::MAX, i64::MIN);
        for t in 0..3 * p {
            let v = tri(t, p);
            assert_eq!(v, r_tri(t, p), "tri({t}, {p})");
            assert!((0..=1024).contains(&v) && v % 2 == 0);
            lo = lo.min(v);
            hi = hi.max(v);
        }
        if p >= 1024 {
            assert_eq!((lo, hi), (0, 1024), "period {p} reaches both ends");
        }
        assert_eq!(tri(0, p), 0);
        assert_eq!(tri(p, p), 0, "periodic with period {p}");
    }
    // A very large t does not overflow the 64-bit product for the mood periods used in practice.
    for t in [1u64 << 40, (1 << 40) + 12345] {
        assert_eq!(tri(t, P_COH), r_tri(t, P_COH));
    }
}

// @spec NC-ZOO-SIM-021
#[test]
fn mood_gains_stay_within_their_ranges_and_hit_both_ends() {
    for (p, name) in [(P_COH, "coh"), (P_SEP, "sep"), (P_ALI, "ali")] {
        let (mut lo, mut hi) = (i64::MAX, i64::MIN);
        for t in 0..p {
            let g = match name {
                "coh" => k_coh(t),
                "sep" => k_sep(t),
                _ => k_ali(t),
            };
            let want = match name {
                "coh" => r_k_coh(t),
                "sep" => r_k_sep(t),
                _ => r_k_ali(t),
            };
            assert_eq!(g, want, "{name} at {t}");
            lo = lo.min(g);
            hi = hi.max(g);
        }
        let (rlo, rhi) = match name {
            "coh" => (3, 12),
            "sep" => (160, 512),
            _ => (64, 256),
        };
        assert_eq!((lo, hi), (rlo, rhi), "{name} over one period");
    }
    // Hand-computed anchors: tri = 0 at t = 0 and tri = 1024 half a period later.
    assert_eq!((k_coh(0), k_sep(0), k_ali(0)), (3, 160, 64));
    assert_eq!((k_coh(750), k_sep(1050), k_ali(1350)), (12, 512, 256));
    for t in [(1u64 << 40) + 77, u64::MAX / 4096] {
        assert!((3..=12).contains(&k_coh(t)) && (160..=512).contains(&k_sep(t)) && (64..=256).contains(&k_ali(t)));
    }
}

// @spec NC-ZOO-SIM-020, NC-ZOO-SIM-022
#[test]
fn attractor_stays_inside_the_park_airspace_and_takes_the_truncating_quotient_before_the_table() {
    // t = 0: x = A_X * SIN[0] / 1024, y = A_Y * SIN[64] / 1024, z = Z_CRUISE.
    assert_eq!(attractor(0), (0, A_Y, Z_CRUISE));
    // t = 10: 10 * 256 / 2399 = 1 (truncated), so x = A_X * SIN[1] / 1024 = 9216 * 25; y still at
    // index 0 + 64; z index 2560 / 1699 = 1 -> 3072 * 25.
    assert_eq!(attractor(10), (230_400, A_Y, Z_CRUISE + 76_800));
    // t = 9: 2304 / 2399 = 0 (a rounded quotient would give 1).
    assert_eq!(attractor(9).0, 0);
    // t = 2520: y index 2520 * 256 / 3359 + 64 = 192 + 64 = 256, reduced mod 256 after the offset.
    assert_eq!(attractor(2520), (2_737_152, 0, 11_918_336));
    let mut rng = SplitMix64::new(0x4154_5452);
    let mut ts: Vec<u64> = (0..30_000).collect();
    ts.extend((0..2_000).map(|_| rng.next() >> 20));
    for t in ts {
        let (x, y, z) = attractor(t);
        assert!((-A_X..=A_X).contains(&x) && (-A_Y..=A_Y).contains(&y) && (Z_CRUISE - A_Z..=Z_CRUISE + A_Z).contains(&z), "attractor({t}) = {:?}", (x, y, z));
        assert_eq!((x, y, z), r_attractor(t), "attractor({t})");
    }
}

// The test-local oracle itself must satisfy the hand-computed anchors the tests above pin, so a
// wrong oracle cannot hide behind a matching implementation.
// @spec NC-ZOO-SIM-020, NC-ZOO-SIM-021, NC-ZOO-SIM-022
#[test]
fn the_test_oracle_satisfies_the_hand_computed_anchors() {
    let t = r_sin_table();
    assert_eq!((t[0], t[64], t[128], t[192], t[1], t[12], t[123]), (0, 1024, 0, -1024, 25, 297, 125));
    assert_eq!((r_ground(0, 0), r_ground(1 << 22, 0), r_ground(R_HILL - 1, 0), r_ground(R_HILL, 0)), (H_HILL, 3 << 20, 1, 0));
    assert_eq!((r_k_coh(0), r_k_sep(0), r_k_ali(0)), (3, 160, 64));
    assert_eq!((r_k_coh(750), r_k_sep(1050), r_k_ali(1350)), (12, 512, 256));
    assert_eq!(r_attractor(0), (0, A_Y, Z_CRUISE));
    assert_eq!(r_attractor(10), (230_400, A_Y, Z_CRUISE + 76_800));
    assert_eq!(r_attractor(2520), (2_737_152, 0, 11_918_336));
    assert_eq!((r_tri(511, 1024), r_tri(512, 1024), r_tri(513, 1024), r_tri(1023, 1024)), (1022, 1024, 1022, 2));
}
