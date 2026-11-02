//! The rules of `zoo-design.md` §3.4 and §3.5 that are functions of a few integers: the helpers
//! (`isqrt`, `iatan2`, the sine table, `tri`, `ground`), the smooth wander, the mood gains, the gust
//! and the breeze, the hawk schedule and the pure steering terms (home, speed control, lift, the
//! harrier's rim term, the ground, cruise and bug cruise terms) and the speed clamp. Nothing here
//! reads anything but its arguments and the constants.
use crate::consts::*;
use nc_datagen::splitmix64_once;

/// `floor(sqrt(n))` for `n` in `0..2^62`: integer Newton iteration from `1 << ((bit_length + 1) / 2)`.
// @spec NC-ZOO-SIM-011
pub fn isqrt(n: i64) -> i64 {
    if n <= 0 {
        return 0;
    }
    let bit_length = 64 - (n as u64).leading_zeros();
    let mut x: i64 = 1 << ((bit_length + 1) / 2);
    loop {
        let y = (x + n / x) / 2;
        if y >= x {
            return x;
        }
        x = y;
    }
}

/// Milliradians in `[-3142, 3142]`.
// @spec NC-ZOO-SIM-010
pub fn iatan2(y: i64, x: i64) -> i32 {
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

/// The knot value of the wander of entity `i` at knot `k`: three components in `[-a, a]` from one
/// SplitMix64 step of `(k << 32) ^ i` (`zoo-design.md` §3.5).
// @spec NC-ZOO-SIM-011
pub fn wander_raw(k: u64, i: u32, a: i64) -> (i64, i64, i64) {
    let h = splitmix64_once((k << 32) ^ i as u64);
    let m = 2 * a + 1;
    (((h & 0xFFFF) as i64) % m - a, (((h >> 16) & 0xFFFF) as i64) % m - a, (((h >> 32) & 0xFFFF) as i64) % m - a)
}

/// The smooth wander of entity `i` at tick `t`: the knot values `k = t / knot` and `k + 1` blended
/// by `f = t mod knot`, so a push drifts from one knot value to the next over `knot` ticks. Each
/// component stays within `[-a, a]`; it equals the knot value at a knot.
// @spec NC-ZOO-SIM-011
pub fn wander(t: u64, i: u32, a: i64, knot: u64) -> (i64, i64, i64) {
    let (k, f) = (t / knot, (t % knot) as i64);
    let (p, q) = (wander_raw(k, i, a), wander_raw(k + 1, i, a));
    let n = knot as i64;
    ((p.0 * (n - f) + q.0 * f) / n, (p.1 * (n - f) + q.1 * f) / n, (p.2 * (n - f) + q.2 * f) / n)
}

/// `round(1024 * sin(2 pi k / 256))` for `k = 0..255`, committed as integer literals.
// @spec NC-ZOO-SIM-022
pub const SIN: [i32; 256] = [
    0, 25, 50, 75, 100, 125, 150, 175, 200, 224, 249, 273, 297, 321, 345, 369,
    392, 415, 438, 460, 483, 505, 526, 548, 569, 590, 610, 630, 650, 669, 688, 706,
    724, 742, 759, 775, 792, 807, 822, 837, 851, 865, 878, 891, 903, 915, 926, 936,
    946, 955, 964, 972, 980, 987, 993, 999, 1004, 1009, 1013, 1016, 1019, 1021, 1023, 1024,
    1024, 1024, 1023, 1021, 1019, 1016, 1013, 1009, 1004, 999, 993, 987, 980, 972, 964, 955,
    946, 936, 926, 915, 903, 891, 878, 865, 851, 837, 822, 807, 792, 775, 759, 742,
    724, 706, 688, 669, 650, 630, 610, 590, 569, 548, 526, 505, 483, 460, 438, 415,
    392, 369, 345, 321, 297, 273, 249, 224, 200, 175, 150, 125, 100, 75, 50, 25,
    0, -25, -50, -75, -100, -125, -150, -175, -200, -224, -249, -273, -297, -321, -345, -369,
    -392, -415, -438, -460, -483, -505, -526, -548, -569, -590, -610, -630, -650, -669, -688, -706,
    -724, -742, -759, -775, -792, -807, -822, -837, -851, -865, -878, -891, -903, -915, -926, -936,
    -946, -955, -964, -972, -980, -987, -993, -999, -1004, -1009, -1013, -1016, -1019, -1021, -1023, -1024,
    -1024, -1024, -1023, -1021, -1019, -1016, -1013, -1009, -1004, -999, -993, -987, -980, -972, -964, -955,
    -946, -936, -926, -915, -903, -891, -878, -865, -851, -837, -822, -807, -792, -775, -759, -742,
    -724, -706, -688, -669, -650, -630, -610, -590, -569, -548, -526, -505, -483, -460, -438, -415,
    -392, -369, -345, -321, -297, -273, -249, -224, -200, -175, -150, -125, -100, -75, -50, -25,
];

/// `SIN[u mod 256]`.
// @spec NC-ZOO-SIM-022
pub fn sin1024(u: u64) -> i64 {
    SIN[(u % 256) as usize] as i64
}

/// The integer triangle wave of period `p`, range `0..=1024`.
// @spec NC-ZOO-SIM-021
pub fn tri(t: u64, p: u64) -> i64 {
    let u = ((t * 1024 / p) % 1024) as i64;
    if u < 512 {
        2 * u
    } else {
        2048 - 2 * u
    }
}

/// The gust level over 1024: `512 + tri(t, P_GUST)`, within `512 ..= 1536`.
// @spec NC-ZOO-SIM-020, NC-ZOO-SIM-022
pub fn gust(t: u64) -> i64 {
    512 + tri(t, P_GUST)
}

/// The hawk schedule: the harrier hunts while `tri(t, P_HAWK) >= HUNT_LEVEL` (1,508 of every 6,007 ticks).
// @spec NC-ZOO-SIM-008, NC-ZOO-SIM-022
pub fn hunting(t: u64) -> bool {
    tri(t, P_HAWK) >= HUNT_LEVEL
}

/// The hill: `H_HILL` at the origin, `0` from `R_HILL` outward (a paraboloid dome).
// @spec NC-ZOO-SIM-022
pub fn ground(x: i64, y: i64) -> i64 {
    let q = (x * x + y * y) >> 16;
    if q >= (R_HILL * R_HILL) >> 16 {
        0
    } else {
        H_HILL - (H_HILL * q) / (1 << 30)
    }
}

/// Mood gains (`zoo-design.md` section 3.4): `K_COH` over 65536.
// @spec NC-ZOO-SIM-021
pub fn k_coh(t: u64) -> i64 {
    3 + (9 * tri(t, P_COH)) / 1024
}
/// `K_SEP` over 65536.
// @spec NC-ZOO-SIM-021
pub fn k_sep(t: u64) -> i64 {
    40 + (88 * tri(t, P_SEP)) / 1024
}
/// `K_ALI` over 1024.
// @spec NC-ZOO-SIM-021
pub fn k_ali(t: u64) -> i64 {
    32 + (96 * tri(t, P_ALI)) / 1024
}

/// The breeze: a travelling shear field in mm/s per tick, a function of position and tick
/// (`zoo-design.md` section 3.5), scaled by the gust level with one division by `2^20` after the
/// product; `p` lies inside the world.
// @spec NC-ZOO-SIM-020, NC-ZOO-SIM-022
pub fn breeze(t: u64, p: &[i64; 3]) -> [i64; 3] {
    let (ux, uy) = (((p[0] + W) >> 16) as u64, ((p[1] + W) >> 16) as u64);
    let g = gust(t);
    [
        B_XY * g * sin1024(uy * 2 + t * 256 / P_BX) / (1 << 20),
        B_XY * g * sin1024(ux * 2 + 64 + t * 256 / P_BY) / (1 << 20),
        B_Z * g * sin1024(ux + uy + t * 256 / P_BZ) / (1 << 20),
    ]
}

/// The home term: horizontal pull toward the summit axis beyond `r_home` (`R_HOME` for birds and
/// predators, `R_HOME_BUG` for bugs).
// @spec NC-ZOO-SIM-028, NC-ZOO-SIM-022
pub fn home(p: &[i64; 3], r_home: i64) -> [i64; 3] {
    let r2 = p[0] * p[0] + p[1] * p[1];
    if r2 <= r_home * r_home {
        return [0; 3];
    }
    let r = isqrt(r2);
    [-p[0] * (r - r_home) / r * K_HOME / 65536, -p[1] * (r - r_home) / r * K_HOME / 65536, 0]
}

/// Speed control toward `cruise` (`V_CRUISE_S[s]` for a bird, `V_BUG_S[s]` for a bug).
// @spec NC-ZOO-SIM-029, NC-ZOO-SIM-022
pub fn speed_control(v: &[i64; 3], cruise: i64) -> [i64; 3] {
    let s = isqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2]);
    if s == 0 {
        return [0; 3];
    }
    [v[0] * (cruise - s) / s * K_SPEED / 1024, v[1] * (cruise - s) / s * K_SPEED / 1024, v[2] * (cruise - s) / s * K_SPEED / 1024]
}

/// The lift term, vertical only: `(G_LIFT * sigma) / cruise - G_LIFT` with `sigma` the speed and
/// `cruise` the species' `V_CRUISE_S[s]`. A bird faster than its cruise speed climbs and a slower
/// one sinks; with the speed control this makes the long shallow swoops of a gliding flock.
// @spec NC-ZOO-SIM-030, NC-ZOO-SIM-022
pub fn lift(v: &[i64; 3], cruise: i64) -> i64 {
    let s = isqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2]);
    (G_LIFT * s) / cruise - G_LIFT
}

/// The harrier's rim term while it soars, horizontal: the pull toward the circle of radius
/// `R_RING` plus the tangential push `(-p_y, p_x) * V_TAN / r`; zero on the axis.
// @spec NC-ZOO-SIM-008, NC-ZOO-SIM-022
pub fn rim(p: &[i64; 3]) -> [i64; 3] {
    let r = isqrt(p[0] * p[0] + p[1] * p[1]);
    if r == 0 {
        return [0; 3];
    }
    [
        (p[0] * (R_RING - r)) / r * K_HOME / 65536 + (-p[1] * V_TAN) / r,
        (p[1] * (R_RING - r)) / r * K_HOME / 65536 + (p[0] * V_TAN) / r,
        0,
    ]
}

/// The ground term, vertical only: `((g + margin) - p_z) * K_GROUND / 65536` below `g + margin`
/// with `g = ground(p_x, p_y)`, else `0` (`margin` is `Z_MARGIN`, or `Z_MARGIN_BUG` for a bug).
// @spec NC-ZOO-SIM-019
pub fn ground_term(p: &[i64; 3], margin: i64) -> i64 {
    let g = ground(p[0], p[1]);
    if p[2] < g + margin {
        ((g + margin) - p[2]) * K_GROUND / 65536
    } else {
        0
    }
}

/// The cruise term, vertical only: `(cruise - p_z) * K_CRUISE / 65536`, toward `Z_CRUISE_S[s]`.
// @spec NC-ZOO-SIM-019
pub fn cruise_term(pz: i64, cruise: i64) -> i64 {
    (cruise - pz) * K_CRUISE / 65536
}

/// The bug cruise term, vertical only: `((ground + Z_BUG) - p_z) * K_BUG_CRUISE / 65536`, so a bug
/// follows the ground over the hill.
// @spec NC-ZOO-SIM-019
pub fn bug_cruise(p: &[i64; 3]) -> i64 {
    ((ground(p[0], p[1]) + Z_BUG) - p[2]) * K_BUG_CRUISE / 65536
}

/// The three-dimensional speed clamp: above `vmax` each component is scaled to `v * vmax / isqrt(s2)`,
/// a zero velocity becomes `(vmin, 0, 0)`, and below `vmin` each component is scaled up the same way.
// @spec NC-ZOO-SIM-007
pub fn clamp_speed(v: [i64; 3], vmin: i64, vmax: i64) -> [i64; 3] {
    let s2 = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
    if s2 > vmax * vmax {
        let s = isqrt(s2);
        v.map(|c| c * vmax / s)
    } else if s2 == 0 {
        [vmin, 0, 0]
    } else if s2 < vmin * vmin {
        let s = isqrt(s2);
        v.map(|c| c * vmin / s)
    } else {
        v
    }
}
