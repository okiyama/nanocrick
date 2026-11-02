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
pub const R_PULSE: i64 = 4 << 20;
pub const MARGIN: i64 = 1 << 21;
pub const V_MIN: i64 = 800;
pub const V_MAX: i64 = 3000;
pub const VP_MIN: i64 = 1200;
pub const VP_MAX: i64 = 3600;
pub const VEL_LIMIT: i64 = 7200;
pub const DV_MAX: i64 = 600;
// `K_COH`, `K_SEP` and `K_ALI` are the mood gains `rules::k_coh`, `k_sep` and `k_ali` (3..12, 160..512, 32..128).
pub const K_FLEE: i64 = 64;
pub const K_HUNT: i64 = 24;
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
pub const K_CRUISE: i64 = 1;
pub const R_HOME: i64 = 8 << 20;
pub const K_HOME: i64 = 8;
pub const V_CRUISE: i64 = 1600;
pub const K_SPEED: i64 = 64;
pub const B_XY: i64 = 40;
pub const B_Z: i64 = 20;
pub const P_BX: u64 = 1201;
pub const P_BY: u64 = 1601;
pub const P_BZ: u64 = 2003;
pub const P_COH: u64 = 2999;
pub const P_SEP: u64 = 4201;
pub const P_ALI: u64 = 5399;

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
        R_PULSE, R_CANOPY, T_TRUNK, R_TREE, R_TRUNK_AVOID, MARGIN, Z_MARGIN, Z_CRUISE, Z_AIR, R_HOME, H_HILL, R_HILL, V_MIN, V_MAX,
        V_CRUISE, VP_MIN, VP_MAX, VEL_LIMIT, DV_MAX, WANDER, ABILITY_COOLDOWN, K_FLEE, K_HUNT, K_WALL, K_PULSE, K_TREE, K_GROUND,
        K_CRUISE, K_HOME, K_SPEED, B_XY, B_Z, P_COH, P_SEP, P_ALI, P_BX, P_BY, P_BZ,
    ];
    let body: Vec<String> = rows.iter().map(|(name, value)| format!("\"{name}\":{value}")).collect();
    format!("{{{}}}", body.join(","))
}
