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
// The fixed two-dimensional gains below are replaced by the mood schedule (`rules::k_coh`, `k_sep`, `k_ali`).
pub const K_COH: i64 = 6;
pub const K_SEP: i64 = 256;
pub const K_FLEE: i64 = 64;
pub const K_HUNT: i64 = 24;
pub const K_BEACON: i64 = 2;
pub const K_WALL: i64 = 32;
pub const K_PULSE: i64 = 96;
pub const K_ALI: i64 = 128;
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
