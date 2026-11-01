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
pub fn wander(t: u64, i: u32) -> (i64, i64) {
    let h = splitmix64_once((t << 32) ^ i as u64);
    let m = 2 * crate::consts::WANDER + 1;
    (((h & 0xFFFF) as i64) % m - crate::consts::WANDER, (((h >> 16) & 0xFFFF) as i64) % m - crate::consts::WANDER)
}
