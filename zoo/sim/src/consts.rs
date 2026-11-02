//! Constants of `zoo-design.md` §3 and §4.
// @spec NC-ZOO-SIM-016, NC-ZOO-ABI-008
pub const TICK_MS: i64 = 50;
pub const TICK_NS: u64 = 50_000_000;
/// Half the world width, micrometers.
pub const W: i64 = 1 << 24;
pub const CELL: i64 = 1 << 20;
/// Separation radii of birds and of bugs.
pub const R_SEP: i64 = 1 << 18;
pub const R_SEP_BUG: i64 = 1 << 17;
pub const R_FLEE: i64 = 3 << 20;
pub const R_HUNT: i64 = 6 << 20;
pub const R_CATCH: i64 = 1 << 17;
pub const R_PULSE: i64 = 4 << 20;
pub const MARGIN: i64 = 1 << 21;
/// Bird speed clamps, predator speed clamps and bug speed clamps, mm/s.
pub const V_MIN: i64 = 800;
pub const V_MAX: i64 = 3000;
pub const VP_MIN: i64 = 1200;
pub const VP_MAX: i64 = 3600;
pub const VB_MIN: i64 = 150;
pub const VB_MAX: i64 = 1500;
pub const VEL_LIMIT: i64 = 7200;
/// Per-component steering clamp per tick, mm/s: birds and predators, and bugs.
pub const DV_MAX: i64 = 150;
pub const DV_MAX_BUG: i64 = 120;
// `K_COH`, `K_SEP` and `K_ALI` are the mood gains `rules::k_coh`, `k_sep` and `k_ali` (3..12, 40..128, 32..128).
pub const K_FLEE: i64 = 64;
pub const K_HUNT: i64 = 24;
pub const K_WALL: i64 = 32;
pub const K_PULSE: i64 = 96;
/// Bug gains over 65536: cohesion, separation, the pull to the height above the ground.
pub const K_COH_BUG: i64 = 2;
pub const K_SEP_BUG: i64 = 64;
pub const K_BUG_CRUISE: i64 = 4;
/// Wander amplitude per component, mm/s, and the spacing of its knots in ticks: birds and predators, then bugs.
pub const WANDER: i64 = 40;
pub const WANDER_BUG: i64 = 80;
pub const KNOT: u64 = 32;
pub const KNOT_BUG: u64 = 16;
/// The lift term's scale per tick (birds).
pub const G_LIFT: i64 = 48;
/// The harrier's tangential push per tick while it soars.
pub const V_TAN: i64 = 30;
pub const ABILITY_COOLDOWN: u64 = 20;
pub const RING_LEN: usize = 64;
pub const MAX_COMMANDS_PER_TICK: usize = 256;
pub const DLQ_RING_LEN: usize = 256;
pub const AUDIO_RING_LEN: usize = 1024;
pub const MAX_SLOT_COUNT: u32 = 65_536;

/// `entity_type` codes; the species of a boid, bug or tree is `anim_state & 3` (a predator's is `0`
/// for a hunter and `1` for a harrier).
pub const BOID: u16 = 0;
pub const PREDATOR: u16 = 1;
pub const BUG: u16 = 2;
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
/// Clearance kept above the ground by birds and predators, and by bugs.
pub const Z_MARGIN: i64 = 2 << 20;
pub const Z_MARGIN_BUG: i64 = 1 << 19;
/// The preferred cruising altitude per bird species; `Z_CRUISE = Z_CRUISE_S[0]` is the predators'.
pub const Z_CRUISE_S: [i64; 4] = [11 << 20, 13 << 20, 8 << 20, 12 << 20];
pub const Z_CRUISE: i64 = Z_CRUISE_S[0];
/// The bugs' preferred height above the ground below them.
pub const Z_BUG: i64 = 3 << 19;
pub const Z_AIR: i64 = 8 << 20;
pub const H_HILL: i64 = 1 << 22;
pub const R_HILL: i64 = 1 << 23;
pub const K_TREE: i64 = 320;
pub const K_GROUND: i64 = 96;
pub const K_CRUISE: i64 = 1;
/// Horizontal radius of the park's airspace for birds and predators, and of the garden for bugs;
/// the rim the harrier soars around between hunts.
pub const R_HOME: i64 = 8 << 20;
pub const R_HOME_BUG: i64 = 1 << 23;
pub const R_RING: i64 = 12 << 20;
pub const K_HOME: i64 = 8;
/// The bird speed the speed control relaxes toward, per species; `V_CRUISE = V_CRUISE_S[0]`.
pub const V_CRUISE_S: [i64; 4] = [1600, 2300, 1100, 1300];
pub const V_CRUISE: i64 = V_CRUISE_S[0];
/// The bug cruise speed per species.
pub const V_BUG_S: [i64; 4] = [500, 900, 350, 700];
/// The speed-control gain over 1024 (birds and bugs): low, a relaxation of about two seconds, so that a
/// speed excursion lasts long enough for the lift to turn it into altitude.
pub const K_SPEED: i64 = 24;
pub const B_XY: i64 = 40;
pub const B_Z: i64 = 20;
pub const P_BX: u64 = 1201;
pub const P_BY: u64 = 1601;
pub const P_BZ: u64 = 2003;
pub const P_COH: u64 = 2999;
pub const P_SEP: u64 = 4201;
pub const P_ALI: u64 = 5399;
/// The gust period and the hawk schedule: the harrier hunts while `tri(t, P_HAWK) >= HUNT_LEVEL`.
pub const P_GUST: u64 = 9001;
pub const P_HAWK: u64 = 6007;
pub const HUNT_LEVEL: i64 = 768;

/// The constants of `zoo-design.md` section 3.4 (and the tick length) as a JSON object keyed by
/// name, the three per-species tables as arrays; the exhibit's build generates `src/sim/consts.ts`
/// from it (`nz_consts_json`). The mood gains are functions, not constants, and are not listed.
// @spec NC-ZOO-ABI-005, NC-ZOO-VIEW-006
pub fn consts_json() -> String {
    macro_rules! table {
        ($($name:ident),* $(,)?) => {
            [$((stringify!($name), $name as i64)),*]
        };
    }
    macro_rules! arrays {
        ($($name:ident),* $(,)?) => {
            [$((stringify!($name), &$name[..])),*]
        };
    }
    let rows = table![
        TICK_MS, TICK_NS, W, Z_MAX, STATIC_SLOTS, N_TREES, MAX_COMMANDS_PER_TICK, CELL, K_NBR, K_PREY, R_SEP, R_SEP_BUG, R_FLEE, R_HUNT, R_CATCH,
        R_PULSE, R_CANOPY, T_TRUNK, R_TREE, R_TRUNK_AVOID, MARGIN, Z_MARGIN, Z_MARGIN_BUG, Z_CRUISE, Z_BUG, Z_AIR, R_HOME, R_HOME_BUG, R_RING,
        H_HILL, R_HILL, V_MIN, V_MAX, V_CRUISE, VP_MIN, VP_MAX, VB_MIN, VB_MAX, VEL_LIMIT, DV_MAX, DV_MAX_BUG, K_SPEED, G_LIFT, K_FLEE, K_HUNT,
        K_WALL, K_PULSE, K_TREE, K_GROUND, K_CRUISE, K_HOME, K_COH_BUG, K_SEP_BUG, K_BUG_CRUISE, V_TAN, B_XY, B_Z, WANDER, WANDER_BUG, KNOT,
        KNOT_BUG, ABILITY_COOLDOWN, P_COH, P_SEP, P_ALI, P_BX, P_BY, P_BZ, P_GUST, P_HAWK, HUNT_LEVEL,
    ];
    let tables = arrays![V_CRUISE_S, Z_CRUISE_S, V_BUG_S];
    let mut body: Vec<String> = rows.iter().map(|(name, value)| format!("\"{name}\":{value}")).collect();
    for (name, values) in tables {
        let items: Vec<String> = values.iter().map(|v| v.to_string()).collect();
        body.push(format!("\"{name}\":[{}]", items.join(",")));
    }
    format!("{{{}}}", body.join(","))
}
