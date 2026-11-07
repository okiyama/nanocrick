//! Profile `0x8011` (`CELL`) slot view and kinds (petri-design §2).
use bytemuck::{Pod, Zeroable};
use core::mem::{offset_of, size_of};

/// Application layout `PETRI_COMMAND` (petri-design §5.1).
pub const LAYOUT_PETRI_COMMAND: u8 = 0x91;
/// Application profile `CELL` (petri-design §2.2).
pub const PROFILE_CELL: u16 = 0x8011;

/// `kind` values (petri-design §2.3).
pub mod kind {
    /// No cell; every byte of the slot is zero.
    pub const EMPTY: u8 = 0;
    /// A creature.
    pub const LIVE: u8 = 1;
    /// A corpse: `color`, `energy`, `lineage` and `generation` kept, every other byte zero.
    pub const REMAINS: u8 = 2;
}

/// Gene indices into `genome` (petri-design §2.2).
pub mod gene {
    pub const SPEED: usize = 0;
    pub const METABOLISM: usize = 1;
    pub const GREED: usize = 2;
    pub const FERTILITY: usize = 3;
    pub const DRIFT: usize = 4;
    pub const WOBBLE: usize = 5;
    pub const VOLATILITY: usize = 6;
    pub const KINSHIP: usize = 7;
}

/// One cell (petri-design §2.2): 64 little-endian bytes, no padding.
// @spec NC-ZOO-PETRI-SIM-001
#[repr(C, align(64))]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug, Default)]
pub struct CellSlot {
    pub kind: u8,
    pub color: [u8; 3],
    pub energy: u32,
    pub age: u32,
    pub rng_state: u32,
    pub lineage: u32,
    pub generation: u32,
    /// `speed`, `metabolism`, `greed`, `fertility`, `drift`, `wobble`, `volatility`, `kinship`.
    pub genome: [u8; 8],
    pub heading: u8,
    /// Bit 0 `DORMANT`; bits 1..7 zero.
    pub flags: u8,
    pub _pad: [u8; 2],
    pub last_meal: u32,
    pub sleep_tick: u32,
    pub _reserved: [u8; 20],
}

/// `flags` bit 0: the cell is dormant (petri-design §4.5).
pub const DORMANT: u8 = 1;
/// The nursery (the spawn zone) is the cells with `max(x, y) < NURSERY`.
pub const NURSERY: u32 = 8;
/// The runway is the cells with `max(x, y) < RUNWAY`; the nursery is its inner part.
pub const RUNWAY: u32 = 32;

const _: () = {
    assert!(cfg!(target_endian = "little"), "slot bytes are viewed in place: the host must be little-endian");
    assert!(size_of::<CellSlot>() == 64);
    assert!(core::mem::align_of::<CellSlot>() == 64);
    assert!(offset_of!(CellSlot, kind) == 0);
    assert!(offset_of!(CellSlot, color) == 1);
    assert!(offset_of!(CellSlot, energy) == 4);
    assert!(offset_of!(CellSlot, age) == 8);
    assert!(offset_of!(CellSlot, rng_state) == 12);
    assert!(offset_of!(CellSlot, lineage) == 16);
    assert!(offset_of!(CellSlot, generation) == 20);
    assert!(offset_of!(CellSlot, genome) == 24);
    assert!(offset_of!(CellSlot, heading) == 32);
    assert!(offset_of!(CellSlot, flags) == 33);
    assert!(offset_of!(CellSlot, _pad) == 34);
    assert!(offset_of!(CellSlot, last_meal) == 36);
    assert!(offset_of!(CellSlot, sleep_tick) == 40);
    assert!(offset_of!(CellSlot, _reserved) == 44);
};

impl CellSlot {
    /// The slot as bytes.
    pub fn to_bytes(&self) -> [u8; 64] {
        bytemuck::cast(*self)
    }
    /// The slot of `bytes`.
    pub fn from_bytes(bytes: &[u8; 64]) -> CellSlot {
        bytemuck::cast(*bytes)
    }
    pub fn is_live(&self) -> bool {
        self.kind == kind::LIVE
    }
    /// LIVE and `DORMANT`.
    pub fn is_dormant(&self) -> bool {
        self.kind == kind::LIVE && self.flags & DORMANT != 0
    }
    /// LIVE and awake: the cell's live-bitmap bit (§4.7).
    pub fn is_active(&self) -> bool {
        self.kind == kind::LIVE && self.flags & DORMANT == 0
    }
    /// Any `kind` other than EMPTY and LIVE counts as REMAINS for the rules (§2.3).
    pub fn is_remains(&self) -> bool {
        self.kind != kind::EMPTY && self.kind != kind::LIVE
    }
    pub fn gene(&self, g: usize) -> u8 {
        self.genome[g]
    }
    pub fn speed(&self) -> u8 {
        self.genome[gene::SPEED]
    }
    pub fn metabolism(&self) -> u8 {
        self.genome[gene::METABOLISM]
    }
    pub fn greed(&self) -> u8 {
        self.genome[gene::GREED]
    }
    pub fn fertility(&self) -> u8 {
        self.genome[gene::FERTILITY]
    }
    pub fn drift(&self) -> u8 {
        self.genome[gene::DRIFT]
    }
    pub fn wobble(&self) -> u8 {
        self.genome[gene::WOBBLE]
    }
    pub fn volatility(&self) -> u8 {
        self.genome[gene::VOLATILITY]
    }
    pub fn kinship(&self) -> u8 {
        self.genome[gene::KINSHIP]
    }
    /// The REMAINS of this cell (§2.3): `kind = 2`, `color`, `energy`, `lineage` and
    /// `generation` kept, every other byte zero.
    // @spec NC-ZOO-PETRI-SIM-002
    pub fn remains(&self) -> CellSlot {
        CellSlot { kind: kind::REMAINS, color: self.color, energy: self.energy, lineage: self.lineage, generation: self.generation, ..CellSlot::default() }
    }
}

/// `round_up(cells, 1024)`: whole 64 KiB Merkle chunks.
pub fn slot_count_for(cells: u64) -> u64 {
    cells.div_ceil(1024) * 1024
}
