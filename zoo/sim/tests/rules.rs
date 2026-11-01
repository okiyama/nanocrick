//! Integer helpers: isqrt, iatan2, wander (zoo-design §3.5).
use nc_datagen::{splitmix64_once, SplitMix64};
use nc_zoo::rules::{iatan2, isqrt, wander};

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
        let want = (((h & 0xFFFF) % 301) as i64 - 150, (((h >> 16) & 0xFFFF) % 301) as i64 - 150);
        let got = wander(t, i);
        assert_eq!(got, want, "wander({t}, {i})");
        assert!((-150..=150).contains(&got.0) && (-150..=150).contains(&got.1));
        assert_eq!(wander(t, i), got, "wander must be a pure function");
    }
}
