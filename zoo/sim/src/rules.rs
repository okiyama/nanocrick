//! Integer helpers of `zoo-design.md` §3.5.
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

/// The wander delta of entity `i` at tick `t`, each component within `[-150, 150]`.
// @spec NC-ZOO-SIM-011
pub fn wander(t: u64, i: u32) -> (i64, i64, i64) {
    let h = splitmix64_once((t << 32) ^ i as u64);
    let m = 2 * WANDER + 1;
    (
        ((h & 0xFFFF) as i64) % m - WANDER,
        (((h >> 16) & 0xFFFF) as i64) % m - WANDER,
        (((h >> 32) & 0xFFFF) as i64) % m - WANDER,
    )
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
    160 + (352 * tri(t, P_SEP)) / 1024
}
/// `K_ALI` over 1024.
// @spec NC-ZOO-SIM-021
pub fn k_ali(t: u64) -> i64 {
    32 + (96 * tri(t, P_ALI)) / 1024
}

/// The breeze: a travelling shear field in mm/s per tick, a function of position and tick
/// (`zoo-design.md` section 3.5); `p` lies inside the world.
// @spec NC-ZOO-SIM-020, NC-ZOO-SIM-022
pub fn breeze(t: u64, p: &[i64; 3]) -> [i64; 3] {
    let (ux, uy) = (((p[0] + W) >> 16) as u64, ((p[1] + W) >> 16) as u64);
    [
        B_XY * sin1024(uy * 2 + t * 256 / P_BX) / 1024,
        B_XY * sin1024(ux * 2 + 64 + t * 256 / P_BY) / 1024,
        B_Z * sin1024(ux + uy + t * 256 / P_BZ) / 1024,
    ]
}

/// The home term: horizontal pull toward the summit axis beyond `R_HOME`.
// @spec NC-ZOO-SIM-028, NC-ZOO-SIM-022
pub fn home(p: &[i64; 3]) -> [i64; 3] {
    let r2 = p[0] * p[0] + p[1] * p[1];
    if r2 <= R_HOME * R_HOME {
        return [0; 3];
    }
    let r = isqrt(r2);
    [-p[0] * (r - R_HOME) / r * K_HOME / 65536, -p[1] * (r - R_HOME) / r * K_HOME / 65536, 0]
}

/// Speed control toward `V_CRUISE` (boids only).
// @spec NC-ZOO-SIM-029, NC-ZOO-SIM-022
pub fn speed_control(v: &[i64; 3]) -> [i64; 3] {
    let s = isqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2]);
    if s == 0 {
        return [0; 3];
    }
    [v[0] * (V_CRUISE - s) / s * K_SPEED / 1024, v[1] * (V_CRUISE - s) / s * K_SPEED / 1024, v[2] * (V_CRUISE - s) / s * K_SPEED / 1024]
}
