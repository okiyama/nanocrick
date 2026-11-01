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
