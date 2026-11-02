//! Integer helpers: isqrt, iatan2, wander, the sine table, tri, ground, breeze, home, speed
//! control and the mood gains (zoo-design §3.4 and §3.5).
mod common;
use common::refsim::*;
use nc_datagen::{splitmix64_once, SplitMix64};
use nc_zoo::consts::*;
use nc_zoo::rules::{breeze, ground, home, iatan2, isqrt, k_ali, k_coh, k_sep, sin1024, speed_control, tri, wander, SIN};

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
    for p in [P_COH, P_SEP, P_ALI, P_BX, P_BY, P_BZ, 3, 1000, 4096] {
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
            _ => (32, 128),
        };
        assert_eq!((lo, hi), (rlo, rhi), "{name} over one period");
    }
    // Hand-computed anchors: tri = 0 at t = 0 and tri = 1024 half a period later.
    // tri(t, P) first reaches 1024 at the first t with t * 1024 / P >= 512, i.e. t = ceil(P / 2).
    assert_eq!((k_coh(0), k_sep(0), k_ali(0)), (3, 160, 32));
    assert_eq!((k_coh(1500), k_sep(2101), k_ali(2700)), (12, 512, 128));
    assert_eq!((k_coh(1499), k_sep(2100), k_ali(2699)), (11, 511, 127), "one tick earlier the gain is just below its maximum");
    for t in [(1u64 << 40) + 77, u64::MAX / 4096] {
        assert!((3..=12).contains(&k_coh(t)) && (160..=512).contains(&k_sep(t)) && (32..=128).contains(&k_ali(t)));
    }
}

// @spec NC-ZOO-SIM-020, NC-ZOO-SIM-022
#[test]
fn breeze_takes_the_truncating_quotient_before_the_table_and_follows_the_hand_computed_anchors() {
    // (t, p, u_x, u_y, breeze): hand-computed from the sine table and the formula of the spec.
    let w = W;
    let cases: [(u64, [i64; 3], [i64; 3]); 8] = [
        // u = (256, 256): x 40 * SIN[512 mod 256 = 0], y 40 * SIN[(512 + 64) mod 256 = 64] = 40, z 20 * SIN[0].
        (0, [0, 0, 0], [0, 40, 0]),
        // u = (3, 5): x 40 * SIN[10] = 40 * 249 / 1024 = 9.7 -> 9, y 40 * SIN[70] = 39.6 -> 39, z 20 * SIN[8] = 3.9 -> 3.
        (0, [-w + 3 * 65536, -w + 5 * 65536, 0], [9, 39, 3]),
        // t * 256 / P is 256 / 192 / 153 (the quotient is taken first): z index 256 + 256 + 153 = 665 mod 256 = 153.
        (1201, [0, 0, 0], [0, 0, -11]),
        // u = (208, 336), drift 1065 / 799 / 639; y index (416 + 64 + 799) mod 256 = 255: SIN[255] = -25 -> -0.97 -> 0 (a floor would give -1).
        (5000, [-3 << 20, 5 << 20, 0], [-39, 0, -13]),
        (5000, [7 << 20, -6 << 20, 0], [21, 40, -7]),
        // The extreme corner: u = (0, 512), drift 26315 / 19740 / 15778.
        (123_456, [-w, w, 0], [-38, 30, -14]),
        (300, [-9 << 20, 2 << 20, 0], [0, 37, -19]),
        // The altitude does not enter the breeze.
        (300, [-9 << 20, 2 << 20, 9 << 20], [0, 37, -19]),
    ];
    for (t, p, want) in cases {
        assert_eq!(breeze(t, &p).to_vec(), want.to_vec(), "breeze({t}, {p:?})");
        assert_eq!(r_breeze(t, p).to_vec(), want.to_vec(), "oracle breeze({t}, {p:?})");
    }
}

// @spec NC-ZOO-SIM-022
#[test]
fn breeze_stays_within_its_amplitudes_for_every_position_in_the_world_and_every_tick() {
    let mut rng = SplitMix64::new(0x4252_4545);
    let mut peak = [0i64; 3];
    // Every cell of the phase grid (u_x, u_y in 0..=512) at several ticks, then random positions and ticks.
    for t in [0u64, 1, 1200, 1201, 2002, 5_000, 123_456, 1 << 40] {
        for ux in 0..=512i64 {
            for uy in (0..=512i64).step_by(7) {
                let p = [ux * 65536 - W, uy * 65536 - W, 0];
                let b = breeze(t, &p);
                assert!(b[0].abs() <= B_XY && b[1].abs() <= B_XY && b[2].abs() <= B_Z, "breeze({t}, {p:?}) = {b:?}");
            }
        }
    }
    for _ in 0..50_000 {
        let p = [(rng.next() % (2 * W as u64 + 1)) as i64 - W, (rng.next() % (2 * W as u64 + 1)) as i64 - W, (rng.next() % (W as u64 + 1)) as i64];
        let t = rng.next() >> 24;
        let b = breeze(t, &p);
        assert_eq!(b, r_breeze(t, p), "breeze({t}, {p:?})");
        assert!(b[0].abs() <= B_XY && b[1].abs() <= B_XY && b[2].abs() <= B_Z);
        for a in 0..3 {
            peak[a] = peak[a].max(b[a].abs());
        }
    }
    assert!(peak[0] >= B_XY - 1 && peak[1] >= B_XY - 1 && peak[2] >= B_Z - 1, "the amplitudes are reached: {peak:?}");
}

// @spec NC-ZOO-SIM-028, NC-ZOO-SIM-022
#[test]
fn home_is_zero_inside_r_home_and_pulls_toward_the_summit_axis_outside() {
    // (p, home): hand-computed. On the x axis at 10 * 2^20: r - R_HOME = 2^21, -p * 2^21 / p = -2^21,
    // * 8 / 65536 = -256.
    let cases: [([i64; 3], [i64; 3]); 10] = [
        ([10 << 20, 0, 5 << 20], [-256, 0, 0]),
        ([-10 << 20, 0, 0], [256, 0, 0]),
        ([0, 12 << 20, 3 << 20], [0, -512, 0]),
        // r = isqrt(9.8e13) = 9899494; the quotient (-p * (r - R) / r) truncates before the scaling: 130.4 -> 130.
        ([7_000_000, 7_000_000, 0], [-130, -130, 0]),
        ([-7_000_000, 7_000_000, 0], [130, -130, 0]),
        ([3_000_000, -14_000_000, 0], [-151, 707, 0]),
        ([-14_000_000, -14_000_000, 16 << 20], [984, 984, 0]),
        // r = R_HOME exactly is inside (<=); just outside, the pull (r - R_HOME) * 8 / 65536 truncates to 0 until r - R_HOME = 8192.
        ([R_HOME, 0, 0], [0, 0, 0]),
        ([R_HOME + 1, 0, 0], [0, 0, 0]),
        ([R_HOME + 8192, 0, 0], [-1, 0, 0]),
    ];
    for (p, want) in cases {
        assert_eq!(home(&p).to_vec(), want.to_vec(), "home({p:?})");
        assert_eq!(r_home(p).to_vec(), want.to_vec(), "oracle home({p:?})");
    }
    assert_eq!(home(&[R_HOME + 8191, 0, 0]), [0, 0, 0]);
    // Inside the airspace nothing, and the vertical component is always zero; outside, the push
    // never points away from the axis.
    let mut rng = SplitMix64::new(0x484F_4D45);
    for _ in 0..50_000 {
        let p = [(rng.next() % (2 * W as u64 + 1)) as i64 - W, (rng.next() % (2 * W as u64 + 1)) as i64 - W, (rng.next() % (W as u64 + 1)) as i64];
        let h = home(&p);
        assert_eq!(h, r_home(p), "home({p:?})");
        assert_eq!(h[2], 0);
        if p[0] * p[0] + p[1] * p[1] <= R_HOME * R_HOME {
            assert_eq!(h, [0, 0, 0], "inside R_HOME: {p:?}");
        } else {
            assert!(h[0] * p[0] + h[1] * p[1] <= 0, "home({p:?}) = {h:?} points away from the axis");
        }
    }
}

// @spec NC-ZOO-SIM-029, NC-ZOO-SIM-022
#[test]
fn speed_control_relaxes_toward_v_cruise_and_is_zero_at_exactly_that_speed() {
    // (v, term): hand-computed. (1000, 0, 0): 1000 * 600 / 1000 = 600, * 64 / 1024 = 37.5 -> 37.
    // (-2000, 1000, 500): s = isqrt(5.25e6) = 2291, factor -691 / 2291 per unit: (603, -301, -150) -> (37, -18, -9).
    let cases: [([i64; 3], [i64; 3]); 9] = [
        ([1000, 0, 0], [37, 0, 0]),
        ([2000, 0, 0], [-25, 0, 0]),
        ([-2000, 1000, 500], [37, -18, -9]),
        ([1, 0, 0], [99, 0, 0]),
        ([0, -3000, 0], [0, 87, 0]),
        ([3000, 3000, -3000], [-129, -129, 129]),
        ([600, 800, -1000], [4, 6, -8]),
        // Speed 1600 exactly: zero; no speed: zero.
        ([1600, 0, 0], [0, 0, 0]),
        ([0, 0, 0], [0, 0, 0]),
    ];
    for (v, want) in cases {
        assert_eq!(speed_control(&v).to_vec(), want.to_vec(), "speed_control({v:?})");
        assert_eq!(r_speed(v).to_vec(), want.to_vec(), "oracle speed_control({v:?})");
    }
    assert_eq!(speed_control(&[0, -1600, 0]), [0, 0, 0]);
    assert_eq!(speed_control(&[960, 1280, 0]), [0, 0, 0], "3-4-5: |v| = 1600");
    // The term never has the sign that moves the speed away from V_CRUISE.
    let mut rng = SplitMix64::new(0x5350_4545);
    for _ in 0..20_000 {
        let v = [(rng.next() % 14_401) as i64 - 7200, (rng.next() % 14_401) as i64 - 7200, (rng.next() % 14_401) as i64 - 7200];
        let s = speed_control(&v);
        assert_eq!(s, r_speed(v), "speed_control({v:?})");
        let dot = s[0] * v[0] + s[1] * v[1] + s[2] * v[2];
        let speed = isqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2]);
        assert!(if speed > V_CRUISE { dot <= 0 } else { dot >= 0 }, "speed_control({v:?}) = {s:?}");
    }
}

// @spec NC-ZOO-SIM-022
#[test]
fn the_six_periods_are_prime() {
    fn is_prime(n: u64) -> bool {
        n >= 2 && (2..).take_while(|d| d * d <= n).all(|d| n % d != 0)
    }
    assert_eq!([P_COH, P_SEP, P_ALI, P_BX, P_BY, P_BZ], [2999, 4201, 5399, 1201, 1601, 2003]);
    for p in [P_COH, P_SEP, P_ALI, P_BX, P_BY, P_BZ] {
        assert!(is_prime(p), "{p} is not prime");
    }
    assert!(!is_prime(2001) && is_prime(2003), "the helper itself");
}

// The test-local oracle itself must satisfy the hand-computed anchors the tests above pin, so a
// wrong oracle cannot hide behind a matching implementation.
// @spec NC-ZOO-SIM-020, NC-ZOO-SIM-021, NC-ZOO-SIM-022, NC-ZOO-SIM-028, NC-ZOO-SIM-029
#[test]
fn the_test_oracle_satisfies_the_hand_computed_anchors() {
    let t = r_sin_table();
    assert_eq!((t[0], t[64], t[128], t[192], t[1], t[12], t[123]), (0, 1024, 0, -1024, 25, 297, 125));
    assert_eq!((r_ground(0, 0), r_ground(1 << 22, 0), r_ground(R_HILL - 1, 0), r_ground(R_HILL, 0)), (H_HILL, 3 << 20, 1, 0));
    assert_eq!((r_k_coh(0), r_k_sep(0), r_k_ali(0)), (3, 160, 32));
    assert_eq!((r_k_coh(1500), r_k_sep(2101), r_k_ali(2700)), (12, 512, 128));
    assert_eq!(r_breeze(0, [0, 0, 0]), [0, 40, 0]);
    assert_eq!(r_home([10 << 20, 0, 0]), [-256, 0, 0]);
    assert_eq!(r_speed([-2000, 1000, 500]), [37, -18, -9]);
    assert_eq!((r_tri(511, 1024), r_tri(512, 1024), r_tri(513, 1024), r_tri(1023, 1024)), (1022, 1024, 1022, 2));
}
