//! `CellSlot` layout and the REMAINS form (petri-design §2).
use core::mem::{align_of, offset_of, size_of};
use nc_petri::slots::{kind, CellSlot};

// @spec NC-ZOO-PETRI-SIM-001
#[test]
fn cell_slot_is_64_bytes_with_the_designed_offsets() {
    assert_eq!(size_of::<CellSlot>(), 64);
    assert_eq!(align_of::<CellSlot>(), 64);
    let offs = [
        offset_of!(CellSlot, kind),
        offset_of!(CellSlot, color),
        offset_of!(CellSlot, energy),
        offset_of!(CellSlot, age),
        offset_of!(CellSlot, rng_state),
        offset_of!(CellSlot, lineage),
        offset_of!(CellSlot, generation),
        offset_of!(CellSlot, genome),
        offset_of!(CellSlot, heading),
        offset_of!(CellSlot, flags),
        offset_of!(CellSlot, _pad),
        offset_of!(CellSlot, last_meal),
        offset_of!(CellSlot, sleep_tick),
        offset_of!(CellSlot, _reserved),
    ];
    assert_eq!(offs, [0, 1, 4, 8, 12, 16, 20, 24, 32, 33, 34, 36, 40, 44]);
    let mut c = CellSlot { genome: [10, 11, 12, 13, 14, 15, 16, 17], ..CellSlot::default() };
    c.energy = 0x0403_0201;
    let b = c.to_bytes();
    assert_eq!(&b[4..8], &[1, 2, 3, 4], "little-endian");
    assert_eq!((c.speed(), c.metabolism(), c.greed(), c.fertility(), c.drift(), c.wobble(), c.volatility(), c.kinship()), (10, 11, 12, 13, 14, 15, 16, 17));
}

// @spec NC-ZOO-PETRI-SIM-002
#[test]
fn remains_keep_colour_energy_lineage_and_generation_only() {
    let c = CellSlot { kind: kind::LIVE, color: [1, 2, 3], energy: 4, age: 5, rng_state: 6, lineage: 7, generation: 8, genome: [9; 8], heading: 3, flags: 1, _pad: [0; 2], last_meal: 10, sleep_tick: 11, _reserved: [0; 20] };
    let r = c.remains();
    assert_eq!(r, CellSlot { kind: kind::REMAINS, color: [1, 2, 3], energy: 4, lineage: 7, generation: 8, ..CellSlot::default() });
}
