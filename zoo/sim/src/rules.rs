//! Integer helpers of `zoo-design.md` §3.5.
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
    let m = 2 * crate::consts::WANDER + 1;
    // Stub: the vertical component (`((h >> 32) & 0xFFFF) mod m - WANDER`) is not computed yet.
    (((h & 0xFFFF) as i64) % m - crate::consts::WANDER, (((h >> 16) & 0xFFFF) as i64) % m - crate::consts::WANDER, 0)
}

/// `round(1024 * sin(2 pi k / 256))`. Stub: zeros until Phase 6 commits the literals.
pub const SIN: [i32; 256] = [0; 256];

/// `SIN[u mod 256]`.
// @spec NC-ZOO-SIM-022
pub fn sin1024(_u: u64) -> i64 {
    todo!("Phase 6")
}

/// The integer triangle wave of period `p`, range `0..=1024`.
// @spec NC-ZOO-SIM-021
pub fn tri(_t: u64, _p: u64) -> i64 {
    todo!("Phase 6")
}

/// The hill: `H_HILL` at the origin, `0` from `R_HILL` outward.
// @spec NC-ZOO-SIM-022
pub fn ground(_x: i64, _y: i64) -> i64 {
    todo!("Phase 6")
}

/// The Lissajous attractor point `(x, y, z)` in micrometers.
// @spec NC-ZOO-SIM-020
pub fn attractor(_t: u64) -> (i64, i64, i64) {
    todo!("Phase 6")
}

/// Mood gains (`zoo-design.md` section 3.4): `K_COH` over 65536.
// @spec NC-ZOO-SIM-021
pub fn k_coh(_t: u64) -> i64 {
    todo!("Phase 6")
}
/// `K_SEP` over 65536.
// @spec NC-ZOO-SIM-021
pub fn k_sep(_t: u64) -> i64 {
    todo!("Phase 6")
}
/// `K_ALI` over 1024.
// @spec NC-ZOO-SIM-021
pub fn k_ali(_t: u64) -> i64 {
    todo!("Phase 6")
}
