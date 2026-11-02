//! Constants of `zoo-design.md` §3 and §4.
// @spec NC-ZOO-SIM-016, NC-ZOO-ABI-008
pub const TICK_MS: i64 = 50;
pub const TICK_NS: u64 = 50_000_000;
/// Half the world width, micrometers.
pub const W: i64 = 1 << 24;
pub const CELL: i64 = 1 << 20;
pub const R_SEP: i64 = 1 << 18;
pub const R_FLEE: i64 = 3 << 20;
pub const R_HUNT: i64 = 6 << 20;
pub const R_CATCH: i64 = 1 << 17;
pub const R_BEACON: i64 = 8 << 20;
pub const R_PULSE: i64 = 4 << 20;
pub const MARGIN: i64 = 1 << 21;
pub const V_MIN: i64 = 800;
pub const V_MAX: i64 = 3000;
pub const VP_MIN: i64 = 1200;
pub const VP_MAX: i64 = 3600;
pub const VEL_LIMIT: i64 = 7200;
pub const DV_MAX: i64 = 600;
// `K_COH`, `K_SEP` and `K_ALI` are the mood gains `rules::k_coh`, `k_sep` and `k_ali` (3..12, 160..512, 64..256).
pub const K_FLEE: i64 = 64;
pub const K_HUNT: i64 = 24;
pub const K_BEACON: i64 = 2;
pub const K_WALL: i64 = 32;
pub const K_PULSE: i64 = 96;
pub const WANDER: i64 = 150;
pub const ABILITY_COOLDOWN: u64 = 20;
pub const RING_LEN: usize = 64;
pub const MAX_COMMANDS_PER_TICK: usize = 256;
pub const DLQ_RING_LEN: usize = 256;
pub const AUDIO_RING_LEN: usize = 1024;
pub const MAX_SLOT_COUNT: u32 = 65_536;

pub const BOID: u16 = 0;
pub const PREDATOR: u16 = 1;
pub const BEACON: u16 = 2;
pub const TREE: u16 = 3;

pub const ALIVE: u32 = 1;
pub const SHIELDED: u32 = 2;
pub const HIT_FLASH: u32 = 4;

pub const SPAWN: u16 = 1;
pub const SET_VELOCITY: u16 = 2;
pub const DAMAGE: u16 = 3;
pub const DESPAWN: u16 = 4;
pub const ABILITY: u16 = 5;
pub const SET_ROTATION: u16 = 6;

pub const POP: u16 = 1;
pub const WHOOSH: u16 = 2;
pub const BLIP: u16 = 3;
pub const ROAR: u16 = 4;
pub const CHIME: u16 = 5;

// ---- the three-dimensional park (zoo-design.md section 3.4) ----
/// Ceiling and (with `W`) the world box `[-W, W] x [-W, W] x [0, Z_MAX]`, micrometers.
pub const Z_MAX: i64 = 1 << 24;
pub const STATIC_SLOTS: u32 = 64;
pub const N_TREES: u32 = 28;
pub const K_NBR: usize = 24;
pub const K_PREY: usize = 64;
pub const R_CANOPY: i64 = 1 << 21;
pub const T_TRUNK: i64 = 1 << 21;
pub const R_TREE: i64 = 3 << 20;
pub const R_TRUNK_AVOID: i64 = 1 << 20;
pub const Z_MARGIN: i64 = 2 << 20;
pub const Z_CRUISE: i64 = 11 << 20;
pub const Z_AIR: i64 = 8 << 20;
pub const H_HILL: i64 = 1 << 22;
pub const R_HILL: i64 = 1 << 23;
pub const K_TREE: i64 = 320;
pub const K_GROUND: i64 = 96;
pub const K_CRUISE: i64 = 2;
pub const K_ATTRACT: i64 = 3;
pub const P_COH: u64 = 1499;
pub const P_SEP: u64 = 2099;
pub const P_ALI: u64 = 2699;
pub const P_AX: u64 = 2399;
pub const P_AY: u64 = 3359;
pub const P_AZ: u64 = 1699;
pub const A_X: i64 = 9 << 20;
pub const A_Y: i64 = 9 << 20;
pub const A_Z: i64 = 3 << 20;

/// The constants of `zoo-design.md` section 3.4 (and the tick length) as a JSON object keyed by
/// name; the exhibit's build generates `src/sim/consts.ts` from it (`nz_consts_json`).
// @spec NC-ZOO-ABI-005, NC-ZOO-VIEW-006
pub fn consts_json() -> String {
    macro_rules! table {
        ($($name:ident),* $(,)?) => {
            [$((stringify!($name), $name as i64)),*]
        };
    }
    let rows = table![
        TICK_MS, TICK_NS, W, Z_MAX, STATIC_SLOTS, N_TREES, MAX_COMMANDS_PER_TICK, CELL, K_NBR, K_PREY, R_SEP, R_FLEE, R_HUNT, R_CATCH,
        R_BEACON, R_PULSE, R_CANOPY, T_TRUNK, R_TREE, R_TRUNK_AVOID, MARGIN, Z_MARGIN, Z_CRUISE, Z_AIR, H_HILL, R_HILL, V_MIN, V_MAX,
        VP_MIN, VP_MAX, VEL_LIMIT, DV_MAX, WANDER, ABILITY_COOLDOWN, K_FLEE, K_HUNT, K_BEACON, K_WALL, K_PULSE, K_TREE, K_GROUND,
        K_CRUISE, K_ATTRACT, P_COH, P_SEP, P_ALI, P_AX, P_AY, P_AZ, A_X, A_Y, A_Z,
    ];
    let body: Vec<String> = rows.iter().map(|(name, value)| format!("\"{name}\":{value}")).collect();
    format!("{{{}}}", body.join(","))
}
