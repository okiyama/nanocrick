//! Profile `0x8010` slot views and the rule-stage masks (ants-design §2, §4.1).
use bytemuck::{Pod, Zeroable};
use core::mem::{offset_of, size_of};

/// Application layout `ANT_COMMAND` (ants-design §5.1).
pub const LAYOUT_ANT_COMMAND: u8 = 0x90;
/// Application profile `ANT` (ants-design §2).
pub const PROFILE_ANT: u16 = 0x8010;

/// `colony_and_state` state values (bits `2..7`).
pub mod state {
    /// No ant; every byte of the slot is zero.
    pub const EMPTY: u32 = 0;
    /// Just spawned.
    pub const IDLE: u32 = 1;
    /// Wandering outward from home.
    pub const FORAGE: u32 = 2;
    /// Returning home with food.
    pub const CARRY: u32 = 3;
    /// Chasing or biting the target.
    pub const FIGHT: u32 = 4;
    /// Absorbing.
    pub const DEAD: u32 = 5;
}

/// Colony ids (bits `0..1` of `colony_and_state`).
pub const RED: u32 = 0;
/// The blue colony.
pub const BLUE: u32 = 1;

/// One ant (ants-design §2.2): 64 little-endian bytes, no padding.
// @spec NC-ZOO-ANTS-SIM-001
#[repr(C, align(64))]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug, Default)]
pub struct AntSlot {
    pub pos_x_mm: i32,
    pub pos_y_mm: i32,
    pub vel_x_mm_s: i32,
    pub vel_y_mm_s: i32,
    /// Bits `0..1` colony, bits `2..7` state, bits `8..31` target slot (`0` = none).
    pub colony_and_state: u32,
    pub health: i32,
    pub pheromone_timer: u32,
    pub rng_state: u32,
    pub home_x_mm: i32,
    pub home_y_mm: i32,
    /// Slack bytes `40..44`: Berserker rage, claimed by `combat`.
    pub rage: u32,
    /// Slack bytes `44..48`: swarm bias (`i16` x in bits 0..15, `i16` y in bits 16..31), claimed by `pheromone`.
    pub swarm_bias: i32,
    /// Slack bytes `48..64`: unclaimed, always zero.
    pub _reserved: [u8; 16],
}

/// The world slot at slot `0` (ants-design §2.3): sixteen little-endian `u32`.
// @spec NC-ZOO-ANTS-SIM-001
#[repr(C, align(64))]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug, Default)]
pub struct WorldSlot {
    pub version: u32,
    pub sense_radius_mm: u32,
    pub dt_ms: u32,
    pub max_speed_mm_s: u32,
    pub jitter_mm_s: u32,
    pub bite_damage: u32,
    pub bite_radius_mm: u32,
    pub rage_div: u32,
    pub rage_max: u32,
    pub forage_radius_mm: u32,
    pub nest_radius_mm: u32,
    pub pheromone_ticks: u32,
    pub swarm_speed_mm_s: u32,
    pub _reserved: [u32; 3],
}

const _: () = {
    assert!(cfg!(target_endian = "little"), "slot bytes are viewed in place: the host must be little-endian");
    assert!(size_of::<AntSlot>() == 64);
    assert!(core::mem::align_of::<AntSlot>() == 64);
    assert!(offset_of!(AntSlot, pos_x_mm) == 0);
    assert!(offset_of!(AntSlot, pos_y_mm) == 4);
    assert!(offset_of!(AntSlot, vel_x_mm_s) == 8);
    assert!(offset_of!(AntSlot, vel_y_mm_s) == 12);
    assert!(offset_of!(AntSlot, colony_and_state) == 16);
    assert!(offset_of!(AntSlot, health) == 20);
    assert!(offset_of!(AntSlot, pheromone_timer) == 24);
    assert!(offset_of!(AntSlot, rng_state) == 28);
    assert!(offset_of!(AntSlot, home_x_mm) == 32);
    assert!(offset_of!(AntSlot, home_y_mm) == 36);
    assert!(offset_of!(AntSlot, rage) == 40);
    assert!(offset_of!(AntSlot, swarm_bias) == 44);
    assert!(offset_of!(AntSlot, _reserved) == 48);
    assert!(size_of::<WorldSlot>() == 64);
    assert!(core::mem::align_of::<WorldSlot>() == 64);
    assert!(offset_of!(WorldSlot, version) == 0);
    assert!(offset_of!(WorldSlot, sense_radius_mm) == 4);
    assert!(offset_of!(WorldSlot, dt_ms) == 8);
    assert!(offset_of!(WorldSlot, max_speed_mm_s) == 12);
    assert!(offset_of!(WorldSlot, jitter_mm_s) == 16);
    assert!(offset_of!(WorldSlot, bite_damage) == 20);
    assert!(offset_of!(WorldSlot, bite_radius_mm) == 24);
    assert!(offset_of!(WorldSlot, rage_div) == 28);
    assert!(offset_of!(WorldSlot, rage_max) == 32);
    assert!(offset_of!(WorldSlot, forage_radius_mm) == 36);
    assert!(offset_of!(WorldSlot, nest_radius_mm) == 40);
    assert!(offset_of!(WorldSlot, pheromone_ticks) == 44);
    assert!(offset_of!(WorldSlot, swarm_speed_mm_s) == 48);
    assert!(offset_of!(WorldSlot, _reserved) == 52);
};

/// The mask of slot bytes `lo..hi` (bit `b`: byte `b`).
pub const fn byte_range(lo: u32, hi: u32) -> u64 {
    let mut m = 0u64;
    let mut b = lo;
    while b < hi {
        m |= 1 << b;
        b += 1;
    }
    m
}

/// `move` owns bytes `0..20` and `28..32`.
pub const MOVE_MASK: u64 = 0x0000_0000_F00F_FFFF;
/// `combat` owns bytes `20..24` and `40..44`.
pub const COMBAT_MASK: u64 = 0x0000_0F00_00F0_0000;
/// `pheromone` owns bytes `24..28` and `44..48`.
pub const PHEROMONE_MASK: u64 = 0x0000_F000_0F00_0000;

// The zoo's counterpart of the runtime's build-time ownership check (ants-design §4.1).
// @spec NC-ZOO-ANTS-SIM-007
const _: () = {
    assert!(MOVE_MASK == byte_range(0, 20) | byte_range(28, 32));
    assert!(COMBAT_MASK == byte_range(20, 24) | byte_range(40, 44));
    assert!(PHEROMONE_MASK == byte_range(24, 28) | byte_range(44, 48));
    assert!(MOVE_MASK & COMBAT_MASK == 0);
    assert!(MOVE_MASK & PHEROMONE_MASK == 0);
    assert!(COMBAT_MASK & PHEROMONE_MASK == 0);
};

impl AntSlot {
    /// The colony bits.
    pub fn colony(&self) -> u32 {
        self.colony_and_state & 3
    }
    /// The state value.
    pub fn state(&self) -> u32 {
        (self.colony_and_state >> 2) & 0x3F
    }
    /// The target slot (`0` = none).
    pub fn target(&self) -> u32 {
        self.colony_and_state >> 8
    }
    /// `IDLE`, `FORAGE`, `CARRY` or `FIGHT`.
    pub fn alive(&self) -> bool {
        matches!(self.state(), state::IDLE..=state::FIGHT)
    }
}

/// `colony | state << 2 | target << 8`.
pub fn pack_cas(colony: u32, st: u32, target: u32) -> u32 {
    (colony & 3) | (st & 0x3F) << 2 | target << 8
}

/// The §2.3 default rule parameters for `tick_hz`, `version = 1`.
pub fn default_world(tick_hz: u32) -> WorldSlot {
    WorldSlot {
        version: 1,
        sense_radius_mm: 2_000,
        dt_ms: 1000 / tick_hz,
        max_speed_mm_s: 10_000,
        jitter_mm_s: 2_000,
        bite_damage: 2,
        bite_radius_mm: 500,
        rage_div: 8,
        rage_max: 255,
        forage_radius_mm: 500_000,
        nest_radius_mm: 100_000,
        pheromone_ticks: 40,
        swarm_speed_mm_s: 5_000,
        _reserved: [0; 3],
    }
}

/// `round_up(N + 1, 1024)` (ants-design §2.1).
pub fn slot_count_for(ants: u32) -> u64 {
    (u64::from(ants) + 1).div_ceil(1024) * 1024
}
