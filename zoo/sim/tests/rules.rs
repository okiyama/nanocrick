//! Integer helpers: isqrt, iatan2, the smooth wander, the sine table, tri, ground, gust, breeze,
//! home, speed control, lift, the rim term, the hawk schedule, the speed clamp and the mood gains
//! (zoo-design §3.4 and §3.5).
mod common;
use common::refsim::*;
use nc_datagen::{splitmix64_once, SplitMix64};
use nc_zoo::consts::*;
use nc_zoo::rules::{
    breeze, bug_cruise, clamp_speed, cruise_term, ground, ground_term, gust, home, hunting, iatan2, isqrt, k_ali, k_coh, k_sep, lift, rim, sin1024, speed_control, tri, wander,
    wander_raw, SIN,
};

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
fn wander_raw_follows_splitmix_of_k_shl_32_xor_i_and_stays_in_range() {
    let mut rng = SplitMix64::new(0x5741_4E44_4552);
    let mut cases: Vec<(u64, u32)> = vec![(0, 0), (0, 1), (1, 0), (u64::MAX, u32::MAX), (1 << 31, 65_535)];
    for _ in 0..20_000 {
        cases.push((rng.next() % 100_000, (rng.next() % 65_536) as u32));
    }
    for a in [WANDER, WANDER_BUG, 1, 7] {
        for &(k, i) in &cases {
            let h = splitmix64_once((k << 32) ^ i as u64);
            let m = 2 * a + 1;
            let want = (((h & 0xFFFF) as i64) % m - a, (((h >> 16) & 0xFFFF) as i64) % m - a, (((h >> 32) & 0xFFFF) as i64) % m - a);
            let got = wander_raw(k, i, a);
            assert_eq!(got, want, "wander_raw({k}, {i}, {a})");
            assert!((-a..=a).contains(&got.0) && (-a..=a).contains(&got.1) && (-a..=a).contains(&got.2));
            assert_eq!(wander_raw(k, i, a), got, "wander_raw must be a pure function");
        }
    }
    // Hand-computed anchors (the SplitMix64 step of (k << 32) ^ i, taken mod 2A + 1): slot 64.
    assert_eq!(wander_raw(0, 64, 40), (31, -30, -25));
    assert_eq!(wander_raw(1, 64, 40), (5, -38, -2));
    assert_eq!(wander_raw(0, 64, 80), (52, 6, 35));
    assert_eq!(wander_raw(1, 64, 80), (-14, 26, 75));
    assert_eq!(wander_raw(2, 100, 40), (-32, -38, 12));
}

// @spec NC-ZOO-SIM-011, NC-ZOO-SIM-022
#[test]
fn wander_blends_the_knot_values_and_equals_them_at_a_knot_and_stays_within_a() {
    for (a, knot) in [(WANDER, KNOT), (WANDER_BUG, KNOT_BUG)] {
        for i in [0u32, 1, 63, 64, 100, 12_345, 65_535] {
            let mut last = wander(0, i, a, knot);
            for t in 0..6 * knot + 3 {
                let got = wander(t, i, a, knot);
                assert_eq!(got, {
                    let w = r_wander(t, i, a, knot);
                    (w[0], w[1], w[2])
                }, "wander({t}, {i}, {a}, {knot})");
                assert!((-a..=a).contains(&got.0) && (-a..=a).contains(&got.1) && (-a..=a).contains(&got.2), "wander({t}, {i}, {a}, {knot}) = {got:?}");
                if t % knot == 0 {
                    assert_eq!(got, wander_raw(t / knot, i, a), "at the knot {}", t / knot);
                }
                // A whim bends the path: from one tick to the next a component moves by at most
                // ceil(2A / KNOT) (the knot values differ by at most 2A over KNOT ticks).
                let step = (2 * a + knot as i64 - 1) / knot as i64;
                assert!((got.0 - last.0).abs() <= step && (got.1 - last.1).abs() <= step && (got.2 - last.2).abs() <= step, "t = {t}: {last:?} -> {got:?}");
                last = got;
            }
        }
    }
    // Hand-computed anchors, slot 64, A = 40, KNOT = 32: knot values (31, -30, -25) and (5, -38, -2).
    // Halfway (f = 16): (31 * 16 + 5 * 16) / 32 = 18, (-30 * 16 - 38 * 16) / 32 = -34, (-25 * 16 - 2 * 16) / 32 = -13.5 -> -13
    // (the division truncates toward zero). One tick before knot 1 it is 5, -37, -2; at tick 5 (f = 5): 26, -31, -21.
    assert_eq!(wander(0, 64, 40, 32), (31, -30, -25));
    assert_eq!(wander(16, 64, 40, 32), (18, -34, -13));
    assert_eq!(wander(31, 64, 40, 32), (5, -37, -2));
    assert_eq!(wander(32, 64, 40, 32), (5, -38, -2));
    assert_eq!(wander(5, 64, 40, 32), (26, -31, -21));
    // A bug's wander: A = 80, KNOT = 16, knot values (52, 6, 35) and (-14, 26, 75); t = 8: (19, 16, 55).
    assert_eq!(wander(8, 64, 80, 16), (19, 16, 55));
    // Entities have unrelated knots.
    assert_ne!(wander(0, 64, 40, 32), wander(0, 65, 40, 32));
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
    for p in [P_COH, P_SEP, P_ALI, P_BX, P_BY, P_BZ, P_GUST, P_HAWK, 3, 1000, 4096] {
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
            "sep" => (40, 128),
            _ => (32, 128),
        };
        assert_eq!((lo, hi), (rlo, rhi), "{name} over one period");
    }
    // Hand-computed anchors: tri = 0 at t = 0 and tri = 1024 half a period later.
    // tri(t, P) first reaches 1024 at the first t with t * 1024 / P >= 512, i.e. t = ceil(P / 2).
    assert_eq!((k_coh(0), k_sep(0), k_ali(0)), (3, 40, 32));
    assert_eq!((k_coh(1500), k_sep(2101), k_ali(2700)), (12, 128, 128));
    assert_eq!((k_coh(1499), k_sep(2100), k_ali(2699)), (11, 127, 127), "one tick earlier the gain is just below its maximum");
    for t in [(1u64 << 40) + 77, u64::MAX / 4096] {
        assert!((3..=12).contains(&k_coh(t)) && (40..=128).contains(&k_sep(t)) && (32..=128).contains(&k_ali(t)));
    }
}

// @spec NC-ZOO-SIM-020, NC-ZOO-SIM-022
#[test]
fn gust_is_512_plus_a_triangle_wave_of_period_9001_between_512_and_1536() {
    // Hand-computed: tri(t, 9001) first reaches 1024 at the first t with t * 1024 / 9001 >= 512, i.e. t = 4501.
    assert_eq!((gust(0), gust(1), gust(2250), gust(4500), gust(4501), gust(4502), gust(9000), gust(9001), gust(9002)), (512, 512, 1022, 1534, 1536, 1536, 514, 512, 512));
    let (mut lo, mut hi) = (i64::MAX, i64::MIN);
    for t in 0..2 * P_GUST + 5 {
        let g = gust(t);
        assert_eq!(g, r_gust(t), "gust({t})");
        assert!((512..=1536).contains(&g), "gust({t}) = {g}");
        lo = lo.min(g);
        hi = hi.max(g);
    }
    assert_eq!((lo, hi), (512, 1536), "both ends are reached");
    for t in [1u64 << 40, (1 << 40) + 4501, u64::MAX / 4096] {
        assert!((512..=1536).contains(&gust(t)));
        assert_eq!(gust(t), r_gust(t));
    }
}

// @spec NC-ZOO-SIM-020, NC-ZOO-SIM-022
#[test]
fn breeze_takes_the_truncating_quotient_before_the_table_and_follows_the_hand_computed_anchors() {
    // (t, p, breeze): hand-computed from the sine table and the formula of the spec, the product
    // B * gust * SIN formed before the one division by 2^20.
    let w = W;
    let cases: [(u64, [i64; 3], [i64; 3]); 8] = [
        // u = (256, 256), gust 512: x 40 * 512 * SIN[512 mod 256 = 0] = 0, y 40 * 512 * SIN[(512 + 64) mod 256 = 64] / 2^20 = 20, z 20 * 512 * SIN[0] = 0.
        (0, [0, 0, 0], [0, 20, 0]),
        // u = (3, 5): x 40 * 512 * SIN[10] = 20480 * 249 / 2^20 = 4.86 -> 4, y 20480 * SIN[70] (1013) = 19.8 -> 19, z 20 * 512 * SIN[8] (200) = 1.95 -> 1.
        (0, [-w + 3 * 65536, -w + 5 * 65536, 0], [4, 19, 1]),
        // gust 784; t * 256 / P is 256 / 192 / 153 (the quotient is taken first): z index 256 + 256 + 153 = 665 mod 256 = 153,
        // SIN[153] = -569: 20 * 784 * -569 / 2^20 = -8.5 -> -8 (truncated toward zero).
        (1201, [0, 0, 0], [0, 0, -8]),
        // gust 1424; u = (208, 336), drift 1065 / 799 / 639; y index (416 + 64 + 799) mod 256 = 255: SIN[255] = -25:
        // 40 * 1424 * -25 / 2^20 = -1.36 -> -1 truncated toward zero (a floor would give -2).
        (5000, [-3 << 20, 5 << 20, 0], [-54, -1, -19]),
        (5000, [7 << 20, -6 << 20, 0], [29, 55, -10]),
        // The extreme corner: u = (0, 512), drift 26315 / 19740 / 15778, gust 1096.
        (123_456, [-w, w, 0], [-41, 33, -15]),
        (300, [-9 << 20, 2 << 20, 0], [0, 21, -10]),
        // The altitude does not enter the breeze.
        (300, [-9 << 20, 2 << 20, 9 << 20], [0, 21, -10]),
    ];
    for (t, p, want) in cases {
        assert_eq!(breeze(t, &p).to_vec(), want.to_vec(), "breeze({t}, {p:?})");
        assert_eq!(r_breeze(t, p).to_vec(), want.to_vec(), "oracle breeze({t}, {p:?})");
    }
    // The gust scales the whole field: at the gust peak (level 1536 from t = 4501 to 4509) a position
    // where the sine is at its crest gives exactly B * 1536 * 1024 / 2^20: 60 horizontally, 30 vertically.
    let mut seen = [false; 3];
    for t in 4501..=4509u64 {
        assert_eq!(gust(t), 1536);
        for ux in 0..=512i64 {
            for uy in (0..=512i64).step_by(3) {
                let b = breeze(t, &[ux * 65536 - W, uy * 65536 - W, 0]);
                for a in 0..2 {
                    seen[a] |= b[a] == 60;
                }
                seen[2] |= b[2] == 30;
            }
        }
    }
    assert_eq!(seen, [true, true, true], "the gust peak reaches 60, 60 and 30 exactly");
}

// @spec NC-ZOO-SIM-022
#[test]
fn breeze_stays_within_the_gusting_amplitudes_for_every_position_in_the_world_and_every_tick() {
    // Horizontally within 40 * 1536 * 1024 / 2^20 = 60, vertically within 20 * 1536 * 1024 / 2^20 = 30.
    let (hx, hz) = (B_XY * 3 / 2, B_Z * 3 / 2);
    assert_eq!((hx, hz), (60, 30));
    let mut rng = SplitMix64::new(0x4252_4545);
    let mut peak = [0i64; 3];
    // Every cell of the phase grid (u_x, u_y in 0..=512) at several ticks, then random positions and ticks.
    for t in [0u64, 1, 1200, 1201, 2002, 4501, 5_000, 123_456, 1 << 40] {
        for ux in 0..=512i64 {
            for uy in (0..=512i64).step_by(7) {
                let p = [ux * 65536 - W, uy * 65536 - W, 0];
                let b = breeze(t, &p);
                assert!(b[0].abs() <= hx && b[1].abs() <= hx && b[2].abs() <= hz, "breeze({t}, {p:?}) = {b:?}");
            }
        }
    }
    for _ in 0..50_000 {
        let p = [(rng.next() % (2 * W as u64 + 1)) as i64 - W, (rng.next() % (2 * W as u64 + 1)) as i64 - W, (rng.next() % (W as u64 + 1)) as i64];
        let t = rng.next() >> 24;
        let b = breeze(t, &p);
        assert_eq!(b, r_breeze(t, p), "breeze({t}, {p:?})");
        assert!(b[0].abs() <= hx && b[1].abs() <= hx && b[2].abs() <= hz);
        for a in 0..3 {
            peak[a] = peak[a].max(b[a].abs());
        }
    }
    assert!(peak[0] >= hx - 10 && peak[1] >= hx - 10 && peak[2] >= hz - 5, "the amplitudes are nearly reached: {peak:?}");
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
        assert_eq!(home(&p, R_HOME).to_vec(), want.to_vec(), "home({p:?})");
        assert_eq!(r_home(p, R_HOME).to_vec(), want.to_vec(), "oracle home({p:?})");
        // The garden's radius R_HOME_BUG = 2^23 is the same circle: the same term.
        assert_eq!(home(&p, R_HOME_BUG).to_vec(), want.to_vec(), "home({p:?}, R_HOME_BUG)");
    }
    assert_eq!(home(&[R_HOME + 8191, 0, 0], R_HOME), [0, 0, 0]);
    // The radius is a parameter: 4 m instead of 8 m, a point at 6 m is 2 m out: -(2 * 2^20) * 8 / 65536 = -256.
    assert_eq!(home(&[6 << 20, 0, 0], 4 << 20), [-256, 0, 0]);
    assert_eq!(home(&[6 << 20, 0, 0], R_HOME), [0, 0, 0]);
    // Inside the airspace nothing, and the vertical component is always zero; outside, the push
    // never points away from the axis.
    let mut rng = SplitMix64::new(0x484F_4D45);
    for _ in 0..50_000 {
        let p = [(rng.next() % (2 * W as u64 + 1)) as i64 - W, (rng.next() % (2 * W as u64 + 1)) as i64 - W, (rng.next() % (W as u64 + 1)) as i64];
        let h = home(&p, R_HOME);
        assert_eq!(h, r_home(p, R_HOME), "home({p:?})");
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
    // (v, term): hand-computed with the gain 24 / 1024. (1000, 0, 0): 1000 * 600 / 1000 = 600, * 24 / 1024 = 14.06 -> 14.
    // (-2000, 1000, 500): s = isqrt(5.25e6) = 2291, factor -691 / 2291 per unit: (603, -301, -150) -> (14, -7, -3).
    let cases: [([i64; 3], [i64; 3]); 9] = [
        ([1000, 0, 0], [14, 0, 0]),
        ([2000, 0, 0], [-9, 0, 0]),
        ([-2000, 1000, 500], [14, -7, -3]),
        ([1, 0, 0], [37, 0, 0]),
        ([0, -3000, 0], [0, 32, 0]),
        ([3000, 3000, -3000], [-48, -48, 48]),
        ([600, 800, -1000], [1, 2, -3]),
        // Speed 1600 exactly: zero; no speed: zero.
        ([1600, 0, 0], [0, 0, 0]),
        ([0, 0, 0], [0, 0, 0]),
    ];
    for (v, want) in cases {
        assert_eq!(speed_control(&v, V_CRUISE_S[0]).to_vec(), want.to_vec(), "speed_control({v:?})");
        assert_eq!(r_speed(v, 1600).to_vec(), want.to_vec(), "oracle speed_control({v:?})");
    }
    assert_eq!(speed_control(&[0, -1600, 0], 1600), [0, 0, 0]);
    assert_eq!(speed_control(&[960, 1280, 0], 1600), [0, 0, 0], "3-4-5: |v| = 1600");
    // The cruise speed is a parameter, one per species of bird and of bug: (1600, 0, 0) relaxes to
    // 2300: (1600 * 700 / 1600) * 24 / 1024 = 16; to 1100: -500 * 24 / 1024 = -11; to 1300: -7;
    // (500, 0, 0) relaxes to 900: 400 * 24 / 1024 = 9; to 350: -150 * 24 / 1024 = -3; to 700: 4.
    for (c, want) in [(1600, 0), (2300, 16), (1100, -11), (1300, -7)] {
        assert_eq!(speed_control(&[1600, 0, 0], c)[0], want, "cruise {c}");
    }
    for (c, want) in [(500, 0), (900, 9), (350, -3), (700, 4)] {
        assert_eq!(speed_control(&[500, 0, 0], c)[0], want, "bug cruise {c}");
    }
    // The term is zero at exactly each species' cruise speed (3-4-5 triangles scaled to reach it).
    for c in V_CRUISE_S.into_iter().chain(V_BUG_S) {
        assert_eq!(speed_control(&[c, 0, 0], c), [0, 0, 0], "cruise {c}");
        assert_eq!(speed_control(&[0, 0, -c], c), [0, 0, 0], "cruise {c}");
        if c % 5 == 0 {
            assert_eq!(speed_control(&[3 * c / 5, 4 * c / 5, 0], c), [0, 0, 0], "3-4-5 at cruise {c}");
        }
    }
    // The term never has the sign that moves the speed away from the cruise speed.
    let mut rng = SplitMix64::new(0x5350_4545);
    for k in 0..20_000 {
        let v = [(rng.next() % 14_401) as i64 - 7200, (rng.next() % 14_401) as i64 - 7200, (rng.next() % 14_401) as i64 - 7200];
        let c = if k % 2 == 0 { V_CRUISE_S[k % 4] } else { V_BUG_S[k % 4] };
        let s = speed_control(&v, c);
        assert_eq!(s, r_speed(v, c), "speed_control({v:?}, {c})");
        let dot = s[0] * v[0] + s[1] * v[1] + s[2] * v[2];
        let speed = isqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2]);
        assert!(if speed > c { dot <= 0 } else { dot >= 0 }, "speed_control({v:?}, {c}) = {s:?}");
    }
}

// @spec NC-ZOO-SIM-030, NC-ZOO-SIM-022
#[test]
fn lift_is_48_sigma_over_the_species_cruise_speed_minus_48_and_zero_at_that_speed() {
    // Hand-computed (the division truncates; G_LIFT = 48): species 0 (1600): sigma 1000 -> 48000 / 1600 - 48 = -18,
    // 2000 -> 60 - 48 = 12, (-2000, 1000, 500) has sigma 2291 -> 109968 / 1600 = 68 -> 20, 0 -> -48, 1 -> -48,
    // 3000 * sqrt(3) = 5196 -> 155 - 48 = 107; the other cruise speeds: (1600) at 2300 -> 76800 / 2300 - 48 = -15,
    // at 1100 -> 21, at 1300 -> 11, and (2300) at 1600 -> 69 - 48 = 21.
    let cases: [([i64; 3], i64, i64); 11] = [
        ([1000, 0, 0], 1600, -18),
        ([2000, 0, 0], 1600, 12),
        ([-2000, 1000, 500], 1600, 20),
        ([1600, 0, 0], 1600, 0),
        ([1600, 0, 0], 2300, -15),
        ([1600, 0, 0], 1100, 21),
        ([1600, 0, 0], 1300, 11),
        ([2300, 0, 0], 1600, 21),
        ([0, 0, 0], 1600, -48),
        ([1, 0, 0], 1600, -48),
        ([3000, 3000, 3000], 1600, 107),
    ];
    for (v, c, want) in cases {
        assert_eq!(lift(&v, c), want, "lift({v:?}, {c})");
        assert_eq!(r_lift(v, c), want, "oracle lift({v:?}, {c})");
    }
    // Zero at each species' cruise speed (and over the next C / 48 mm/s, where the truncated quotient is 48).
    for c in V_CRUISE_S {
        assert_eq!(lift(&[c, 0, 0], c), 0, "cruise {c}");
        assert_eq!(lift(&[0, -c, 0], c), 0);
        if c % 5 == 0 {
            assert_eq!(lift(&[3 * c / 5, 0, 4 * c / 5], c), 0, "3-4-5 at cruise {c}");
        }
        assert_eq!(lift(&[c - 1, 0, 0], c), -1, "one below the cruise speed sinks");
        // The truncated quotient stays 48 up to 49 c / 48 (exclusive), so the band of zero lift is c ..< ceil(49 c / 48).
        let up = (49 * c + 47) / 48;
        assert_eq!(lift(&[up - 1, 0, 0], c), 0, "cruise {c}: just below the band's top");
        assert_eq!(lift(&[up, 0, 0], c), 1, "cruise {c}: the band's top climbs"); 
    }
    // Non-decreasing in the speed and bounded below by -48.
    let mut rng = SplitMix64::new(0x4C49_4654);
    for _ in 0..20_000 {
        let v = [(rng.next() % 14_401) as i64 - 7200, (rng.next() % 14_401) as i64 - 7200, (rng.next() % 14_401) as i64 - 7200];
        let c = V_CRUISE_S[(rng.next() % 4) as usize];
        assert_eq!(lift(&v, c), r_lift(v, c));
        assert!(lift(&v, c) >= -48);
        let faster = [v[0] * 2, v[1] * 2, v[2] * 2];
        assert!(lift(&faster, c) >= lift(&v, c));
    }
}

// @spec NC-ZOO-SIM-008, NC-ZOO-SIM-022
#[test]
fn the_rim_term_pulls_toward_the_ring_circle_and_pushes_counterclockwise_around_it() {
    // Hand-computed: r = isqrt(p_x^2 + p_y^2); per horizontal axis ((p_a * (R_RING - r)) / r) * 8 / 65536 plus
    // (-p_y * 30 / r, p_x * 30 / r). On the circle (12 * 2^20) the pull vanishes and the push is (0, 30) at +x;
    // at (0, 6 * 2^20) the pull is 6291456 * 8 / 65536 = 768 outward and the push -30; 14 m out the pull is
    // -(2 * 2^20) * 8 / 65536 = -256; 11.5 m out (12058624) it is +64 and 12.5 m out -64.
    let cases: [([i64; 3], [i64; 3]); 9] = [
        ([12 << 20, 0, 0], [0, 30, 0]),
        ([-(12 << 20), 0, 0], [0, -30, 0]),
        ([0, 12 << 20, 0], [-30, 0, 0]),
        ([0, 6 << 20, 0], [-30, 768, 0]),
        ([14 << 20, 0, 0], [-256, 30, 0]),
        ([12_058_624, 0, 0], [64, 30, 0]),
        ([13_107_200, 0, 0], [-64, 30, 0]),
        ([0, -12_058_624, 0], [30, -64, 0]),
        ([0, 0, 0], [0, 0, 0]),
    ];
    for (p, want) in cases {
        assert_eq!(rim(&p).to_vec(), want.to_vec(), "rim({p:?})");
        assert_eq!(r_rim(p).to_vec(), want.to_vec(), "oracle rim({p:?})");
    }
    // The vertical component is always zero; inside the ring the radial part points outward, outside it inward.
    let mut rng = SplitMix64::new(0x5249_4D21);
    for _ in 0..20_000 {
        let p = [(rng.next() % (2 * W as u64 + 1)) as i64 - W, (rng.next() % (2 * W as u64 + 1)) as i64 - W, (rng.next() % (W as u64 + 1)) as i64];
        let t = rim(&p);
        assert_eq!(t.to_vec(), r_rim(p).to_vec(), "rim({p:?})");
        assert_eq!(t[2], 0);
        let r = isqrt(p[0] * p[0] + p[1] * p[1]);
        if r > 0 {
            // The tangential component is (-p_y, p_x) * 30 / r up to the truncation of each part: at most 1 per axis.
            let tang = ((-p[1] * 30) / r, (p[0] * 30) / r);
            let pull = (t[0] - tang.0, t[1] - tang.1);
            let radial = pull.0 * p[0] + pull.1 * p[1];
            assert!(if r < R_RING { radial >= 0 } else { radial <= 0 }, "rim({p:?}) = {t:?}");
        }
    }
}

// @spec NC-ZOO-SIM-008, NC-ZOO-SIM-022
#[test]
fn the_harrier_hunts_on_exactly_1508_ticks_of_each_6007_tick_period() {
    // tri(t, 6007) >= 768 holds for u = t * 1024 / 6007 in 384 ..= 640, i.e. for t in 2253 ..= 3760.
    for (t, want) in [(0u64, false), (2252, false), (2253, true), (3000, true), (3760, true), (3761, false), (6006, false), (6007, false), (6007 + 2253, true), (6007 + 3760, true), (6007 + 3761, false)] {
        assert_eq!(hunting(t), want, "hunting({t})");
        assert_eq!(r_hunting(t), want, "oracle hunting({t})");
    }
    for period in 0..3u64 {
        let n = (period * P_HAWK..(period + 1) * P_HAWK).filter(|&t| hunting(t)).count();
        assert_eq!(n, 1508, "period {period}");
    }
    // Periodic with period 6007 (the quotient t * 1024 / 6007 gains exactly 1024 per period).
    for t in [1u64 << 40, (1 << 40) + 2253, (1 << 40) + 3760, (1 << 40) + 3761, u64::MAX / 4096] {
        assert_eq!(hunting(t), hunting(t % P_HAWK), "t = {t}");
        assert_eq!(hunting(t), r_hunting(t));
    }
}

// @spec NC-ZOO-SIM-007, NC-ZOO-SIM-022
#[test]
fn the_speed_clamp_scales_to_the_bounds_and_falls_back_to_the_minimum_along_x() {
    // Per type: (min, max) = birds (800, 3000), predators (1200, 3600), bugs (150, 1500).
    for (vmin, vmax) in [(V_MIN, V_MAX), (VP_MIN, VP_MAX), (VB_MIN, VB_MAX)] {
        assert_eq!(clamp_speed([0, 0, 0], vmin, vmax), [vmin, 0, 0], "zero speed falls back to ({vmin}, 0, 0)");
        assert_eq!(clamp_speed([vmin, 0, 0], vmin, vmax), [vmin, 0, 0], "exactly the minimum is untouched");
        assert_eq!(clamp_speed([0, -vmax, 0], vmin, vmax), [0, -vmax, 0], "exactly the maximum is untouched");
        let v = clamp_speed([vmax * 3, -vmax * 4, 0], vmin, vmax);
        assert_eq!(v, [vmax * 3 / 5, -vmax * 4 / 5, 0], "scaled down to the maximum along its direction");
        let v = clamp_speed([1, -1, 0], vmin, vmax);
        assert!(v[0] >= vmin / 2 && v[1] <= -vmin / 2 && isqrt(v[0] * v[0] + v[1] * v[1]) >= vmin - 2, "scaled up to the minimum: {v:?}");
    }
    // Hand-computed: (3, 4, 0) for bugs: s = 5, 3 * 150 / 5 = 90 and 4 * 150 / 5 = 120; (6000, 8000, 0): 900 and 1200;
    // (-3000, 0, 4000) for predators: s = 5000 > 3600: -2160 and 2880; a speed inside the bounds is unchanged.
    assert_eq!(clamp_speed([3, 4, 0], VB_MIN, VB_MAX), [90, 120, 0]);
    assert_eq!(clamp_speed([6000, 8000, 0], VB_MIN, VB_MAX), [900, 1200, 0]);
    assert_eq!(clamp_speed([-3000, 0, 4000], VP_MIN, VP_MAX), [-2160, 0, 2880]);
    assert_eq!(clamp_speed([1000, 0, 0], VB_MIN, VB_MAX), [1000, 0, 0]);
}

// @spec NC-ZOO-SIM-019, NC-ZOO-SIM-022
#[test]
fn the_ground_cruise_and_bug_cruise_terms_follow_the_hand_computed_values() {
    // The ground term (g + margin - p_z) * 96 / 65536 below g + margin, else 0; the cruise term
    // (cruise - p_z) * 1 / 65536; the bug cruise ((g + Z_BUG) - p_z) * 4 / 65536.
    // Flat meadow (g = 0): 2000000 up with margin 2^21: (2097152 - 2000000) * 96 / 65536 = 142; with the bug margin 2^19 at 400000: 182.
    assert_eq!(ground_term(&[8 << 20, 0, 2_000_000], Z_MARGIN), 142);
    assert_eq!(ground_term(&[8 << 20, 0, 400_000], Z_MARGIN_BUG), 182);
    assert_eq!(ground_term(&[8 << 20, 0, Z_MARGIN], Z_MARGIN), 0, "at the margin: 0");
    assert_eq!(ground_term(&[8 << 20, 0, Z_MARGIN - 1000], Z_MARGIN), 1);
    // Over the summit g = 2^22: 300000 above it the bird margin gives (4194304 + 2097152 - 4494304) * 96 / 65536 = 2632, the bug margin 328.
    assert_eq!(ground_term(&[0, 0, (4 << 20) + 300_000], Z_MARGIN), 2632);
    assert_eq!(ground_term(&[0, 0, (4 << 20) + 300_000], Z_MARGIN_BUG), 328);
    // Cruise: 2000000 up with Z_CRUISE_S[0]: (11534336 - 2000000) / 65536 = 145; at 11 * 2^20 toward 13, 8 and 12 * 2^20: 32, -48, 16.
    assert_eq!(cruise_term(2_000_000, Z_CRUISE_S[0]), 145);
    assert_eq!(cruise_term(11 << 20, Z_CRUISE_S[1]), 32);
    assert_eq!(cruise_term(11 << 20, Z_CRUISE_S[2]), -48);
    assert_eq!(cruise_term(11 << 20, Z_CRUISE_S[3]), 16);
    // Bug cruise: at the bottom of the meadow (3 * 2^19 - 0) * 4 / 65536 = 96; at the foot of the summit 352 (g = 2^22 and
    // z = 0: (4194304 + 1572864) * 4 / 65536); at g + Z_BUG exactly 0; 10 m up over the meadow -288.
    assert_eq!(bug_cruise(&[8 << 20, 0, 0]), 96);
    assert_eq!(bug_cruise(&[0, 0, 0]), 352);
    assert_eq!(bug_cruise(&[0, 0, (4 << 20) + (3 << 19)]), 0);
    assert_eq!(bug_cruise(&[0, 0, 10 << 20]), -288);
}

// @spec NC-ZOO-SIM-022
#[test]
fn the_eight_periods_are_prime() {
    fn is_prime(n: u64) -> bool {
        n >= 2 && (2..).take_while(|d| d * d <= n).all(|d| n % d != 0)
    }
    assert_eq!([P_COH, P_SEP, P_ALI, P_BX, P_BY, P_BZ, P_GUST, P_HAWK], [2999, 4201, 5399, 1201, 1601, 2003, 9001, 6007]);
    for p in [P_COH, P_SEP, P_ALI, P_BX, P_BY, P_BZ, P_GUST, P_HAWK] {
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
    assert_eq!((r_k_coh(0), r_k_sep(0), r_k_ali(0)), (3, 40, 32));
    assert_eq!((r_k_coh(1500), r_k_sep(2101), r_k_ali(2700)), (12, 128, 128));
    assert_eq!((r_gust(0), r_gust(4501), r_gust(9001)), (512, 1536, 512));
    assert_eq!(r_breeze(0, [0, 0, 0]), [0, 20, 0]);
    assert_eq!(r_home([10 << 20, 0, 0], R_HOME), [-256, 0, 0]);
    assert_eq!(r_speed([-2000, 1000, 500], 1600), [14, -7, -3]);
    assert_eq!((r_lift([1000, 0, 0], 1600), r_lift([2000, 0, 0], 1600), r_lift([1600, 0, 0], 2300)), (-18, 12, -15));
    assert_eq!(r_wander(16, 64, 40, 32), [18, -34, -13]);
    assert_eq!(r_rim([12 << 20, 0, 0]), [0, 30, 0]);
    assert_eq!((r_hunting(2252), r_hunting(2253), r_hunting(3760), r_hunting(3761)), (false, true, true, false));
    assert_eq!((r_tri(511, 1024), r_tri(512, 1024), r_tri(513, 1024), r_tri(1023, 1024)), (1022, 1024, 1022, 2));
}
