// SPIKE (untracked, report only): a WGSL port of zoo/sim/src/sim.rs `tick_step` steps 1-4 (zoo-design.md §3.3-§3.5)
// for a byte-parity experiment against the Rust module. Not production code.
//
// Integer model: every state value is i32/u32; the i64 intermediates of the Rust rules are carried either in i32
// where a range proof shows they fit (see the report), or as u64 magnitudes in vec2<u32>(lo, hi) with exact helpers:
// mul32x32 (32x32 -> 64), add/sub/shift/compare, a long division by a divisor below 2^25, a digit-by-digit isqrt.
// No floating-point value is used anywhere. No atomics. Every thread of the steer and catch passes writes only its
// own 64-byte slot.

struct Clock {
    t_lo: u32,
    t_hi: u32,
    // bit 0 steer boids, 1 predators, 2 bugs, 3 trees (velocity zero + HIT_FLASH clear), 4 the catch pass
    mask: u32,
    slot_count: u32,
    n2: u32,
    _p0: u32,
    _p1: u32,
    _p2: u32,
    // derived from t by `prologue`
    k_coh: i32,
    k_sep: i32,
    k_ali: i32,
    gust: i32,
    hunting: u32,
    tbx: u32,
    tby: u32,
    tbz: u32,
    kb: u32,
    fb: u32,
    kg: u32,
    fg: u32,
};

struct SortStage {
    k: u32,
    j: u32,
};

@group(0) @binding(0) var<storage, read> src: array<u32>;
@group(0) @binding(1) var<storage, read_write> dst: array<u32>;
@group(0) @binding(2) var<storage, read_write> keys: array<u32>;
@group(0) @binding(3) var<storage, read_write> starts: array<u32>;
@group(0) @binding(4) var<storage, read_write> clk: Clock;
@group(0) @binding(5) var<uniform> stage: SortStage;
@group(0) @binding(6) var<storage, read> SIN: array<i32>;

// ---- constants (zoo/sim/src/consts.rs) ----
const W: i32 = 16777216;            // 1 << 24
const Z_MAX: i32 = 16777216;
const MARGIN: i32 = 2097152;        // 1 << 21
const R_SEP: i32 = 262144;          // 1 << 18
const R_SEP_BUG: i32 = 131072;      // 1 << 17
const R_FLEE: i32 = 3145728;        // 3 << 20
const R_TREE: i32 = 3145728;        // 3 << 20
const R_TRUNK_AVOID: i32 = 1048576; // 1 << 20
const Z_MARGIN: i32 = 2097152;      // 2 << 20
const Z_MARGIN_BUG: i32 = 524288;   // 1 << 19
const Z_BUG: i32 = 1572864;         // 3 << 19
const H_HILL: i32 = 4194304;        // 1 << 22
const R_HOME: i32 = 8388608;        // 8 << 20
const R_HOME_BUG: i32 = 8388608;    // 1 << 23
const R_RING: i32 = 12582912;       // 12 << 20
const V_MIN: i32 = 800;
const V_MAX: i32 = 3000;
const VP_MIN: i32 = 1200;
const VP_MAX: i32 = 3600;
const VB_MIN: i32 = 150;
const VB_MAX: i32 = 1500;
const DV_MAX: i32 = 150;
const DV_MAX_BUG: i32 = 120;
const WANDER: i32 = 40;
const WANDER_BUG: i32 = 80;
const G_LIFT: i32 = 48;
const V_TAN: i32 = 30;
const B_XY: i32 = 40;
const B_Z: i32 = 20;
const K_NBR: u32 = 24u;
const K_PREY: i32 = 64;
const Z_CRUISE: i32 = 11534336;     // Z_CRUISE_S[0]

// u64 squares of the radii, as vec2(lo, hi)
const CELL_SQ = vec2<u32>(0u, 256u);        // 2^40
const R_SEP_SQ = vec2<u32>(0u, 16u);        // 2^36
const R_SEP_BUG_SQ = vec2<u32>(0u, 4u);     // 2^34
const R_FLEE_SQ = vec2<u32>(0u, 2304u);     // 9 * 2^40
const R_HUNT_SQ = vec2<u32>(0u, 9216u);     // 36 * 2^40
const R_TREE_SQ = vec2<u32>(0u, 2304u);     // 9 * 2^40
const R_TRUNK_SQ = vec2<u32>(0u, 256u);     // 2^40
const R_CATCH_SQ = vec2<u32>(0u, 4u);       // 2^34
const R_HOME_SQ = vec2<u32>(0u, 16384u);    // 2^46

// starts[] layout: boid grid 16385 offsets, bug grid 16385, tree grid 1025, predator range 2
const BOID_OFF: u32 = 0u;
const BUG_OFF: u32 = 16385u;
const TREE_OFF: u32 = 32770u;
const PRED_OFF: u32 = 33795u;
const STARTS_LEN: u32 = 33797u;

// SIN[k] = round(1024 sin(2 pi k / 256)) (rules.rs SIN), uploaded once by the host into binding 6
fn v_cruise_s(s: u32) -> i32 {
    return select(select(select(1300, 1100, s == 2u), 2300, s == 1u), 1600, s == 0u);
}
fn z_cruise_s(s: u32) -> i32 {
    return select(select(select(12582912, 8388608, s == 2u), 13631488, s == 1u), 11534336, s == 0u);
}
fn v_bug_s(s: u32) -> i32 {
    return select(select(select(700, 350, s == 2u), 900, s == 1u), 500, s == 0u);
}

// ---- u64 as vec2<u32>(lo, hi) ----
fn add64(a: vec2<u32>, b: vec2<u32>) -> vec2<u32> {
    let lo = a.x + b.x;
    return vec2<u32>(lo, a.y + b.y + select(0u, 1u, lo < a.x));
}
fn sub64(a: vec2<u32>, b: vec2<u32>) -> vec2<u32> {
    return vec2<u32>(a.x - b.x, a.y - b.y - select(0u, 1u, a.x < b.x));
}
fn lt64(a: vec2<u32>, b: vec2<u32>) -> bool {
    return a.y < b.y || (a.y == b.y && a.x < b.x);
}
fn shr64(a: vec2<u32>, s: u32) -> vec2<u32> {
    if (s == 0u) {
        return a;
    }
    if (s >= 32u) {
        return vec2<u32>(a.y >> (s - 32u), 0u);
    }
    return vec2<u32>((a.x >> s) | (a.y << (32u - s)), a.y >> s);
}
fn shl64(a: vec2<u32>, s: u32) -> vec2<u32> {
    if (s == 0u) {
        return a;
    }
    if (s >= 32u) {
        return vec2<u32>(0u, a.x << (s - 32u));
    }
    return vec2<u32>(a.x << s, (a.y << s) | (a.x >> (32u - s)));
}
fn xor64(a: vec2<u32>, b: vec2<u32>) -> vec2<u32> {
    return a ^ b;
}
// full 64-bit product of two u32
fn mul32x32(a: u32, b: u32) -> vec2<u32> {
    let a0 = a & 0xFFFFu;
    let a1 = a >> 16u;
    let b0 = b & 0xFFFFu;
    let b1 = b >> 16u;
    let p00 = a0 * b0;
    let p01 = a0 * b1;
    let p10 = a1 * b0;
    let p11 = a1 * b1;
    let mid = p01 + p10;
    let midc = select(0u, 0x10000u, mid < p01);
    let lo = p00 + (mid << 16u);
    let loc = select(0u, 1u, lo < p00);
    return vec2<u32>(lo, p11 + (mid >> 16u) + midc + loc);
}
// low 64 bits of a 64x64 product (wrapping, as Rust's u64::wrapping_mul)
fn mul64(a: vec2<u32>, b: vec2<u32>) -> vec2<u32> {
    var r = mul32x32(a.x, b.x);
    r.y = r.y + a.x * b.y + a.y * b.x;
    return r;
}
// u64 / d for 0 < d < 2^16: four base-2^16 digits; full u64 quotient
fn div64_small(n: vec2<u32>, d: u32) -> vec2<u32> {
    let n3 = n.y >> 16u;
    let q3 = n3 / d;
    var r = n3 % d;
    let n2 = (r << 16u) | (n.y & 0xFFFFu);
    let q2 = n2 / d;
    r = n2 % d;
    let n1 = (r << 16u) | (n.x >> 16u);
    let q1 = n1 / d;
    r = n1 % d;
    let n0 = (r << 16u) | (n.x & 0xFFFFu);
    let q0 = n0 / d;
    return vec2<u32>((q1 << 16u) | q0, (q3 << 16u) | q2);
}
// u64 / d for 0 < d < 2^25 with a quotient below 2^32: base-2^7 long division (r < d, so (r << 7) | digit < 2^32)
fn div64_u32(n: vec2<u32>, d: u32) -> u32 {
    var r = n.y >> 31u;
    var q = r / d;
    r = r % d;
    for (var c = 0u; c < 9u; c++) {
        let at = 56u - 7u * c;
        let digit = shr64(n, at).x & 0x7Fu;
        r = (r << 7u) | digit;
        q = (q << 7u) | (r / d);
        r = r % d;
    }
    return q;
}
// floor(sqrt(n)) for a u32: digit by digit (equals the Rust Newton iteration, which returns floor(sqrt(n)))
fn isqrt32(n: u32) -> u32 {
    var rem = 0u;
    var root = 0u;
    for (var i = 0u; i < 16u; i++) {
        rem = (rem << 2u) | ((n >> (30u - 2u * i)) & 3u);
        root = root << 1u;
        let test = (root << 1u) | 1u;
        if (rem >= test) {
            rem = rem - test;
            root = root | 1u;
        }
    }
    return root;
}
// floor(sqrt(n)) for a u64
fn isqrt64(n: vec2<u32>) -> u32 {
    if (n.y == 0u) {
        return isqrt32(n.x);
    }
    var rem = vec2<u32>(0u, 0u);
    var root = 0u;
    for (var i = 0u; i < 32u; i++) {
        let two = shr64(n, 62u - 2u * i).x & 3u;
        rem = shl64(rem, 2u);
        rem.x = rem.x | two;
        root = root << 1u;
        let test = add64(shl64(vec2<u32>(root, 0u), 1u), vec2<u32>(1u, 0u));
        if (!lt64(rem, test)) {
            rem = sub64(rem, test);
            root = root | 1u;
        }
    }
    return root;
}
fn sq64(x: i32) -> vec2<u32> {
    let a = u32(abs(x));
    return mul32x32(a, a);
}
fn dist2(a: vec3<i32>, b: vec3<i32>) -> vec2<u32> {
    return add64(add64(sq64(a.x - b.x), sq64(a.y - b.y)), sq64(a.z - b.z));
}
// trunc((a * b) / d) with the product formed in 64 bits; 0 < d < 2^25; the quotient fits an i32
fn muldiv(a: i32, b: i32, d: u32) -> i32 {
    let q = i32(div64_u32(mul32x32(u32(abs(a)), u32(abs(b))), d));
    return select(q, -q, (a < 0) != (b < 0));
}
// trunc((a * k) / 2^s) with the product formed in 64 bits; k >= 0
fn mulshr(a: i32, k: u32, s: u32) -> i32 {
    let q = i32(shr64(mul32x32(u32(abs(a)), k), s).x);
    return select(q, -q, a < 0);
}
fn mulshr3(a: vec3<i32>, k: u32, s: u32) -> vec3<i32> {
    return vec3<i32>(mulshr(a.x, k, s), mulshr(a.y, k, s), mulshr(a.z, k, s));
}
// a signed i64 accumulator in two's complement
fn acc_i64(acc: vec2<u32>, x: i32) -> vec2<u32> {
    return add64(acc, vec2<u32>(bitcast<u32>(x), select(0u, 0xFFFFFFFFu, x < 0)));
}
// trunc(a / 2^s) for a two's-complement i64 whose quotient fits an i32
fn i64_div_pow2(a: vec2<u32>, s: u32) -> i32 {
    let neg = (a.y & 0x80000000u) != 0u;
    let mag = select(a, sub64(vec2<u32>(0u, 0u), a), neg);
    let q = i32(shr64(mag, s).x);
    return select(q, -q, neg);
}

// ---- table access ----
fn pos_src(i: u32) -> vec3<i32> {
    let b = i * 16u;
    return vec3<i32>(bitcast<i32>(src[b]), bitcast<i32>(src[b + 1u]), bitcast<i32>(src[b + 10u]));
}
fn vel_src(i: u32) -> vec3<i32> {
    let b = i * 16u;
    return vec3<i32>(bitcast<i32>(src[b + 2u]), bitcast<i32>(src[b + 3u]), bitcast<i32>(src[b + 11u]));
}
fn pos_dst(i: u32) -> vec3<i32> {
    let b = i * 16u;
    return vec3<i32>(bitcast<i32>(dst[b]), bitcast<i32>(dst[b + 1u]), bitcast<i32>(dst[b + 10u]));
}
fn species_src(i: u32) -> u32 {
    return (src[i * 16u + 6u] >> 16u) & 3u;
}
fn cell_axis(p: i32) -> i32 {
    return clamp((p + W) >> 20u, 0, 31);
}
fn cell_z(p: i32) -> i32 {
    return clamp(p >> 20u, 0, 15);
}

// ---- integer helpers of §3.5 ----
fn iatan2(y: i32, x: i32) -> i32 {
    if (x == 0 && y == 0) {
        return 0;
    }
    let ax = abs(x);
    let ay = abs(y);
    let t = (min(ax, ay) * 1024) / max(ax, ay);
    var a = (t * 785) / 1024 + (273 * t * (1024 - t)) / 1048576;
    if (ay > ax) {
        a = 1571 - a;
    }
    if (x < 0) {
        a = 3142 - a;
    }
    if (y < 0) {
        a = -a;
    }
    return a;
}
fn tri(t: vec2<u32>, p: u32) -> i32 {
    let u = i32(div64_small(shl64(t, 10u), p).x & 1023u);
    return select(2048 - 2 * u, 2 * u, u < 512);
}
fn splitmix(x: vec2<u32>) -> vec2<u32> {
    var z = add64(x, vec2<u32>(0x7F4A7C15u, 0x9E3779B9u));
    z = mul64(xor64(z, shr64(z, 30u)), vec2<u32>(0x1CE4E5B9u, 0xBF58476Du));
    z = mul64(xor64(z, shr64(z, 27u)), vec2<u32>(0x133111EBu, 0x94D049BBu));
    return xor64(z, shr64(z, 31u));
}
fn wander_raw(k: u32, i: u32, a: i32) -> vec3<i32> {
    // splitmix64_once((k << 32) ^ i): only the low 32 bits of k survive the shift
    let h = splitmix(vec2<u32>(i, k));
    let m = u32(2 * a + 1);
    return vec3<i32>(i32((h.x & 0xFFFFu) % m) - a, i32(((h.x >> 16u) & 0xFFFFu) % m) - a, i32((h.y & 0xFFFFu) % m) - a);
}
fn wander(i: u32, a: i32, k: u32, f: u32, knot: i32) -> vec3<i32> {
    let p = wander_raw(k, i, a);
    let q = wander_raw(k + 1u, i, a);
    let fi = i32(f);
    return (p * (knot - fi) + q * fi) / knot;
}
fn ground(x: i32, y: i32) -> i32 {
    let s = add64(sq64(x), sq64(y));
    // q = s >> 16 >= 2^30  <=>  s >= 2^46; else H_HILL - (H_HILL * q) / 2^30 = H_HILL - (s >> 24)
    if (s.y >= 16384u) {
        return 0;
    }
    return H_HILL - i32(shr64(s, 24u).x);
}
fn breeze(p: vec3<i32>) -> vec3<i32> {
    let ux = u32((p.x + W) >> 16u);
    let uy = u32((p.y + W) >> 16u);
    let g = clk.gust;
    return vec3<i32>(
        (B_XY * g * SIN[(uy * 2u + clk.tbx) & 255u]) / 1048576,
        (B_XY * g * SIN[(ux * 2u + 64u + clk.tby) & 255u]) / 1048576,
        (B_Z * g * SIN[(ux + uy + clk.tbz) & 255u]) / 1048576,
    );
}
fn home(p: vec3<i32>, r_home: i32) -> vec3<i32> {
    let r2 = add64(sq64(p.x), sq64(p.y));
    if (!lt64(R_HOME_SQ, r2)) {
        return vec3<i32>(0);
    }
    let r = isqrt64(r2);
    let k = i32(r) - r_home;
    return vec3<i32>(mulshr(muldiv(-p.x, k, r), 8u, 16u), mulshr(muldiv(-p.y, k, r), 8u, 16u), 0);
}
fn speed_control(v: vec3<i32>, cruise: i32) -> vec3<i32> {
    let s = i32(isqrt32(u32(v.x * v.x + v.y * v.y + v.z * v.z)));
    if (s == 0) {
        return vec3<i32>(0);
    }
    return ((v * (cruise - s)) / s) * 24 / 1024;
}
fn lift(v: vec3<i32>, cruise: i32) -> i32 {
    let s = i32(isqrt32(u32(v.x * v.x + v.y * v.y + v.z * v.z)));
    return (G_LIFT * s) / cruise - G_LIFT;
}
fn rim(p: vec3<i32>) -> vec3<i32> {
    let r = isqrt64(add64(sq64(p.x), sq64(p.y)));
    if (r == 0u) {
        return vec3<i32>(0);
    }
    let k = R_RING - i32(r);
    return vec3<i32>(
        mulshr(muldiv(p.x, k, r), 8u, 16u) + muldiv(-p.y, V_TAN, r),
        mulshr(muldiv(p.y, k, r), 8u, 16u) + muldiv(p.x, V_TAN, r),
        0,
    );
}
fn ground_term(p: vec3<i32>, margin: i32) -> i32 {
    let g = ground(p.x, p.y);
    if (p.z < g + margin) {
        return ((g + margin) - p.z) * 96 / 65536;
    }
    return 0;
}
fn cruise_term(pz: i32, cruise: i32) -> i32 {
    return (cruise - pz) / 65536;
}
fn bug_cruise(p: vec3<i32>) -> i32 {
    return ((ground(p.x, p.y) + Z_BUG) - p.z) * 4 / 65536;
}
fn wall(p: vec3<i32>) -> vec3<i32> {
    let e = W - MARGIN;
    var d = vec3<i32>(0);
    if (p.x > e) {
        d.x = mulshr(e - p.x, 32u, 16u);
    } else if (p.x < -e) {
        d.x = mulshr(-e - p.x, 32u, 16u);
    }
    if (p.y > e) {
        d.y = mulshr(e - p.y, 32u, 16u);
    } else if (p.y < -e) {
        d.y = mulshr(-e - p.y, 32u, 16u);
    }
    if (p.z > Z_MAX - MARGIN) {
        d.z = mulshr((Z_MAX - MARGIN) - p.z, 32u, 16u);
    }
    return d;
}
fn clamp_speed(v: vec3<i32>, vmin: i32, vmax: i32) -> vec3<i32> {
    let s2 = v.x * v.x + v.y * v.y + v.z * v.z;
    if (s2 > vmax * vmax) {
        let s = i32(isqrt32(u32(s2)));
        return (v * vmax) / s;
    } else if (s2 == 0) {
        return vec3<i32>(vmin, 0, 0);
    } else if (s2 < vmin * vmin) {
        let s = i32(isqrt32(u32(s2)));
        return (v * vmin) / s;
    }
    return v;
}
fn finish(v: vec3<i32>, dv: vec3<i32>, lim: i32, vmin: i32, vmax: i32) -> vec3<i32> {
    return clamp_speed(v + clamp(dv, vec3<i32>(-lim), vec3<i32>(lim)), vmin, vmax);
}

// ---- the tree term: alive trees in the 7 x 7 horizontal cells, cell-index then slot order ----
fn tree_term(p: vec3<i32>, cx: i32, cy: i32) -> vec3<i32> {
    var avoid = vec3<i32>(0);
    for (var ny = max(cy - 3, 0); ny <= min(cy + 3, 31); ny++) {
        for (var nx = max(cx - 3, 0); nx <= min(cx + 3, 31); nx++) {
            let c = u32(ny * 32 + nx);
            let b1 = starts[TREE_OFF + c + 1u];
            for (var k = starts[TREE_OFF + c]; k < b1; k++) {
                let tp = pos_src(keys[k] & 0xFFFFu);
                let dh2 = add64(sq64(p.x - tp.x), sq64(p.y - tp.y));
                let d2 = add64(dh2, sq64(p.z - tp.z));
                if (lt64(d2, R_TREE_SQ)) {
                    let d = isqrt64(d2);
                    if (d == 0u) {
                        avoid.x += R_TREE;
                    } else {
                        let k2 = R_TREE - i32(d);
                        avoid += vec3<i32>(muldiv(p.x - tp.x, k2, d), muldiv(p.y - tp.y, k2, d), muldiv(p.z - tp.z, k2, d));
                    }
                }
                if (lt64(dh2, R_TRUNK_SQ) && p.z < tp.z) {
                    let dh = isqrt64(dh2);
                    if (dh == 0u) {
                        avoid.x += R_TRUNK_AVOID;
                    } else {
                        let k2 = R_TRUNK_AVOID - i32(dh);
                        avoid.x += muldiv(p.x - tp.x, k2, dh);
                        avoid.y += muldiv(p.y - tp.y, k2, dh);
                    }
                }
            }
        }
    }
    return mulshr3(avoid, 320u, 16u);
}

// ---- the neighbour scan of a boid or a bug (§3.4 "Neighbour scan"), with the visit inlined ----
struct Nb {
    hits: u32,
    same: i32,
    sum_p: vec3<i32>,
    sum_v: vec3<i32>,
    sep: vec3<i32>,
};

fn neighbours(i: u32, p: vec3<i32>, s: u32, off: u32, r_sep: i32, r_sep_sq: vec2<u32>) -> Nb {
    var nb = Nb(0u, 0, vec3<i32>(0), vec3<i32>(0), vec3<i32>(0));
    let cx = cell_axis(p.x);
    let cy = cell_axis(p.y);
    let cz = cell_z(p.z);
    let start = i % 27u;
    for (var q = 0u; q < 27u; q++) {
        var pidx = start + q;
        if (pidx >= 27u) {
            pidx -= 27u;
        }
        let nz = cz + i32(pidx / 9u) - 1;
        let ny = cy + i32((pidx / 3u) % 3u) - 1;
        let nx = cx + i32(pidx % 3u) - 1;
        if (nx < 0 || nx >= 32 || ny < 0 || ny >= 32 || nz < 0 || nz >= 16) {
            continue;
        }
        let c = u32((nz * 32 + ny) * 32 + nx);
        let b0 = starts[off + c];
        let m = starts[off + c + 1u] - b0;
        if (m == 0u) {
            continue;
        }
        let s0 = i % m;
        for (var k = 0u; k < m; k++) {
            var idx = s0 + k;
            if (idx >= m) {
                idx -= m;
            }
            let j = keys[b0 + idx] & 0xFFFFu;
            if (j == i) {
                continue;
            }
            let op = pos_src(j);
            let d2 = dist2(p, op);
            if (lt64(CELL_SQ, d2)) {
                continue;
            }
            nb.hits += 1u;
            if (species_src(j) == s) {
                nb.same += 1;
                nb.sum_p += op;
                nb.sum_v += vel_src(j);
            }
            if (lt64(d2, r_sep_sq)) {
                let d = isqrt64(d2);
                if (d == 0u) {
                    nb.sep.x += r_sep;
                } else {
                    let k2 = r_sep - i32(d);
                    nb.sep += vec3<i32>(muldiv(p.x - op.x, k2, d), muldiv(p.y - op.y, k2, d), muldiv(p.z - op.z, k2, d));
                }
            }
            if (nb.hits == K_NBR) {
                return nb;
            }
        }
    }
    return nb;
}

fn steer_boid(i: u32) -> vec3<i32> {
    let p = pos_src(i);
    let v = vel_src(i);
    let s = species_src(i);
    let nb = neighbours(i, p, s, BOID_OFF, R_SEP, R_SEP_SQ);
    var dv = vec3<i32>(0);
    if (nb.same > 0) {
        dv += mulshr3(nb.sum_p / nb.same - p, u32(clk.k_coh), 16u);
        dv += mulshr3(nb.sum_v / nb.same - v, u32(clk.k_ali), 10u);
    }
    dv += mulshr3(nb.sep, u32(clk.k_sep), 16u);
    var fx = vec2<u32>(0u, 0u);
    var fy = vec2<u32>(0u, 0u);
    var fz = vec2<u32>(0u, 0u);
    let pe = starts[PRED_OFF + 1u];
    for (var q = starts[PRED_OFF]; q < pe; q++) {
        let qp = pos_src(keys[q] & 0xFFFFu);
        let d2 = dist2(p, qp);
        if (lt64(d2, R_FLEE_SQ)) {
            let k2 = R_FLEE - i32(isqrt64(d2));
            fx = acc_i64(fx, muldiv(p.x - qp.x, k2, u32(R_FLEE)));
            fy = acc_i64(fy, muldiv(p.y - qp.y, k2, u32(R_FLEE)));
            fz = acc_i64(fz, muldiv(p.z - qp.z, k2, u32(R_FLEE)));
        }
    }
    // flee * K_FLEE / 65536 = trunc(flee / 1024)
    dv += vec3<i32>(i64_div_pow2(fx, 10u), i64_div_pow2(fy, 10u), i64_div_pow2(fz, 10u));
    dv += tree_term(p, cell_axis(p.x), cell_axis(p.y));
    dv += wall(p);
    dv += wander(i, WANDER, clk.kb, clk.fb, 32);
    dv += breeze(p);
    dv += home(p, R_HOME);
    dv += speed_control(v, v_cruise_s(s));
    dv.z += ground_term(p, Z_MARGIN) + cruise_term(p.z, z_cruise_s(s)) + lift(v, v_cruise_s(s));
    return finish(v, dv, DV_MAX, V_MIN, V_MAX);
}

fn steer_bug(i: u32) -> vec3<i32> {
    let p = pos_src(i);
    let v = vel_src(i);
    let s = species_src(i);
    let nb = neighbours(i, p, s, BUG_OFF, R_SEP_BUG, R_SEP_BUG_SQ);
    var dv = vec3<i32>(0);
    if (nb.same > 0) {
        dv += mulshr3(nb.sum_p / nb.same - p, 2u, 16u);
    }
    dv += mulshr3(nb.sep, 64u, 16u);
    dv += tree_term(p, cell_axis(p.x), cell_axis(p.y));
    dv += wall(p);
    dv += wander(i, WANDER_BUG, clk.kg, clk.fg, 16);
    dv += breeze(p) / 2;
    dv += home(p, R_HOME_BUG);
    dv += speed_control(v, v_bug_s(s));
    dv.z += ground_term(p, Z_MARGIN_BUG) + bug_cruise(p);
    return finish(v, dv, DV_MAX_BUG, VB_MIN, VB_MAX);
}

fn steer_predator(i: u32) -> vec3<i32> {
    let p = pos_src(i);
    let v = vel_src(i);
    let cx = cell_axis(p.x);
    let cy = cell_axis(p.y);
    let cz = cell_z(p.z);
    let harrier = species_src(i) == 1u;
    var dv = vec3<i32>(0);
    var st = vec3<i32>(0);
    if (!harrier || clk.hunting != 0u) {
        var n = 0;
        var sp = vec3<i32>(0);
        let start = i % 2197u;
        var done = false;
        for (var q = 0u; q < 2197u && !done; q++) {
            var pidx = start + q;
            if (pidx >= 2197u) {
                pidx -= 2197u;
            }
            let nz = cz + i32(pidx / 169u) - 6;
            let ny = cy + i32((pidx / 13u) % 13u) - 6;
            let nx = cx + i32(pidx % 13u) - 6;
            if (nx < 0 || nx >= 32 || ny < 0 || ny >= 32 || nz < 0 || nz >= 16) {
                continue;
            }
            let c = u32((nz * 32 + ny) * 32 + nx);
            let b0 = starts[BOID_OFF + c];
            let m = starts[BOID_OFF + c + 1u] - b0;
            if (m == 0u) {
                continue;
            }
            let s0 = i % m;
            for (var k = 0u; k < m; k++) {
                var idx = s0 + k;
                if (idx >= m) {
                    idx -= m;
                }
                let j = keys[b0 + idx] & 0xFFFFu;
                if (j == i) {
                    continue;
                }
                let op = pos_src(j);
                if (!lt64(dist2(p, op), R_HUNT_SQ)) {
                    continue;
                }
                n += 1;
                sp += op;
                if (n == K_PREY) {
                    done = true;
                    break;
                }
            }
        }
        if (n > 0) {
            dv = mulshr3(sp / n - p, 24u, 16u);
        }
        st = home(p, R_HOME);
    } else {
        st = rim(p);
    }
    dv += tree_term(p, cx, cy);
    dv += wall(p);
    dv += st;
    dv += wander(i, WANDER, clk.kb, clk.fb, 32);
    dv.z += ground_term(p, Z_MARGIN) + cruise_term(p.z, Z_CRUISE);
    return finish(v, dv, DV_MAX, VP_MIN, VP_MAX);
}

// Position step, wall, ceiling and ground reflections and the heading, written to dst.
fn integrate(i: u32, vin: vec3<i32>) {
    var v = vin;
    var p = pos_src(i) + v * 50;
    if (p.x > W) {
        p.x = W;
        v.x = -abs(v.x);
    } else if (p.x < -W) {
        p.x = -W;
        v.x = abs(v.x);
    }
    if (p.y > W) {
        p.y = W;
        v.y = -abs(v.y);
    } else if (p.y < -W) {
        p.y = -W;
        v.y = abs(v.y);
    }
    if (p.z > Z_MAX) {
        p.z = Z_MAX;
        v.z = -abs(v.z);
    }
    let g = ground(p.x, p.y);
    if (p.z < g) {
        p.z = g;
        v.z = abs(v.z);
    }
    let b = i * 16u;
    dst[b] = bitcast<u32>(p.x);
    dst[b + 1u] = bitcast<u32>(p.y);
    dst[b + 10u] = bitcast<u32>(p.z);
    dst[b + 2u] = bitcast<u32>(v.x);
    dst[b + 3u] = bitcast<u32>(v.y);
    dst[b + 11u] = bitcast<u32>(v.z);
    dst[b + 4u] = bitcast<u32>(iatan2(v.y, v.x));
}

// ================================ entry points ================================

// The per-tick scalars of §3.4-§3.5 from t (u64): mood gains, gust, hawk schedule, breeze phases, wander knots.
@compute @workgroup_size(1)
fn prologue() {
    let t = vec2<u32>(clk.t_lo, clk.t_hi);
    clk.k_coh = 3 + (9 * tri(t, 2999u)) / 1024;
    clk.k_sep = 40 + (88 * tri(t, 4201u)) / 1024;
    clk.k_ali = 32 + (96 * tri(t, 5399u)) / 1024;
    clk.gust = 512 + tri(t, 9001u);
    clk.hunting = select(0u, 1u, tri(t, 6007u) >= 768);
    let t256 = shl64(t, 8u);
    clk.tbx = div64_small(t256, 1201u).x & 255u;
    clk.tby = div64_small(t256, 1601u).x & 255u;
    clk.tbz = div64_small(t256, 2003u).x & 255u;
    clk.kb = shr64(t, 5u).x;
    clk.fb = t.x & 31u;
    clk.kg = shr64(t, 4u).x;
    clk.fg = t.x & 15u;
}

@compute @workgroup_size(1)
fn advance() {
    clk.t_lo = clk.t_lo + 1u;
    if (clk.t_lo == 0u) {
        clk.t_hi = clk.t_hi + 1u;
    }
}

// Step 2 keys: (grid << 30) | (cell << 16) | slot; a stable sort by cell is a sort of these unique keys.
@compute @workgroup_size(256)
fn build_keys(@builtin(global_invocation_id) g: vec3<u32>) {
    let i = g.x;
    if (i >= clk.n2) {
        return;
    }
    var key = 0xFFFFFFFFu;
    if (i < clk.slot_count) {
        let b = i * 16u;
        if ((src[b + 7u] & 1u) != 0u) {
            let ty = src[b + 6u] & 0xFFFFu;
            let cx = u32(cell_axis(bitcast<i32>(src[b])));
            let cy = u32(cell_axis(bitcast<i32>(src[b + 1u])));
            let cz = u32(cell_z(bitcast<i32>(src[b + 10u])));
            if (ty == 0u) {
                key = (((cz * 32u + cy) * 32u + cx) << 16u) | i;
            } else if (ty == 2u) {
                key = (1u << 30u) | (((cz * 32u + cy) * 32u + cx) << 16u) | i;
            } else if (ty == 3u) {
                key = (2u << 30u) | ((cy * 32u + cx) << 16u) | i;
            } else if (ty == 1u) {
                key = (3u << 30u) | i;
            }
        }
    }
    keys[i] = key;
}

// One compare-exchange stage (k, j) of a bitonic sort over n2 keys: one thread per pair.
@compute @workgroup_size(256)
fn bitonic(@builtin(global_invocation_id) g: vec3<u32>) {
    let t = g.x;
    if (t >= clk.n2 / 2u) {
        return;
    }
    let j = stage.j;
    let i = ((t & ~(j - 1u)) << 1u) | (t & (j - 1u));
    let l = i | j;
    let a = keys[i];
    let b = keys[l];
    if ((a > b) == ((i & stage.k) == 0u)) {
        keys[i] = b;
        keys[l] = a;
    }
}

fn lower_bound(x: u32) -> u32 {
    var lo = 0u;
    var hi = arrayLength(&keys);
    while (lo < hi) {
        let mid = (lo + hi) >> 1u;
        if (keys[mid] < x) {
            lo = mid + 1u;
        } else {
            hi = mid;
        }
    }
    return lo;
}

// Cell start offsets of the three grids and the predator range, by binary search over the sorted keys.
@compute @workgroup_size(256)
fn build_starts(@builtin(global_invocation_id) g: vec3<u32>) {
    let e = g.x;
    if (e >= STARTS_LEN) {
        return;
    }
    var x = 0xFFFFFFFFu;
    if (e < BUG_OFF) {
        x = e << 16u;
    } else if (e < TREE_OFF) {
        x = (1u << 30u) + ((e - BUG_OFF) << 16u);
    } else if (e < PRED_OFF) {
        x = (2u << 30u) + ((e - TREE_OFF) << 16u);
    } else if (e == PRED_OFF) {
        x = 3u << 30u;
    }
    starts[e] = lower_bound(x);
}

// Steps 1 and 3: one thread per slot, reading the input table (the copy), writing only its own output slot.
@compute @workgroup_size(64)
fn steer(@builtin(global_invocation_id) g: vec3<u32>) {
    let i = g.x;
    if (i >= clk.slot_count) {
        return;
    }
    let b = i * 16u;
    for (var w = 0u; w < 16u; w++) {
        dst[b + w] = src[b + w];
    }
    let flags = src[b + 7u];
    if ((flags & 1u) == 0u) {
        return;
    }
    let ty = src[b + 6u] & 0xFFFFu;
    var bit = 8u;
    if (ty == 0u) {
        bit = 1u;
    } else if (ty == 1u) {
        bit = 2u;
    } else if (ty == 2u) {
        bit = 4u;
    }
    if ((clk.mask & bit) == 0u) {
        return;
    }
    dst[b + 7u] = flags & ~4u;
    if (ty == 0u) {
        integrate(i, steer_boid(i));
    } else if (ty == 1u) {
        integrate(i, steer_predator(i));
    } else if (ty == 2u) {
        integrate(i, steer_bug(i));
    } else {
        dst[b + 2u] = 0u;
        dst[b + 3u] = 0u;
        dst[b + 11u] = 0u;
    }
}

// Step 4: catches on the integrated positions; one thread per slot, writing only its own boid slot.
@compute @workgroup_size(64)
fn catches(@builtin(global_invocation_id) g: vec3<u32>) {
    let i = g.x;
    if (i >= clk.slot_count || (clk.mask & 16u) == 0u) {
        return;
    }
    let b = i * 16u;
    var flags = dst[b + 7u];
    if ((flags & 1u) == 0u || (dst[b + 6u] & 0xFFFFu) != 0u) {
        return;
    }
    let bp = pos_dst(i);
    var health = bitcast<i32>(dst[b + 5u]);
    var hit = false;
    let pe = starts[PRED_OFF + 1u];
    for (var q = starts[PRED_OFF]; q < pe; q++) {
        let j = keys[q] & 0xFFFFu;
        if ((dst[j * 16u + 6u] >> 16u) != 0u) {
            continue;
        }
        if (lt64(dist2(bp, pos_dst(j)), R_CATCH_SQ)) {
            health = health - 1;
            flags = flags | 4u;
            hit = true;
        }
    }
    if (hit && health <= 0) {
        flags = flags & ~1u;
    }
    dst[b + 5u] = bitcast<u32>(health);
    dst[b + 7u] = flags;
}
