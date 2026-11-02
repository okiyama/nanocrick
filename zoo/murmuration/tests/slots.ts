import { CONSTS } from "../src/sim/consts";
// Slot-table words and a synthetic table builder for rendering tests (the tests, unlike the exhibit, may write slot bytes).
export const SLOT_WORDS = 16;

/** NCSTATE.cpy word indices of the twelve profile 2 fields (NC-ZOO-ABI-008: `pos_z_um` at byte 40, `vel_z_mm_s` at 44). */
export const WORD = {
    pos_x_um: 0,
    pos_y_um: 1,
    vel_x_mm_s: 2,
    vel_y_mm_s: 3,
    rotation_mrad: 4,
    health: 5,
    type_anim: 6,
    state_flags: 7,
    owner_player_id: 8,
    last_ability_tick: 9,
    pos_z_um: 10,
    vel_z_mm_s: 11,
} as const;

export const TYPE = { BOID: 0, PREDATOR: 1, BUG: 2, TREE: 3 } as const;
export const ALIVE = 1;
export const HIT_FLASH = 4;

export interface SynthSlot {
    slot: number;
    type: number;
    anim?: number;
    /** micrometres */
    x: number;
    y: number;
    z: number;
    /** mm/s */
    vx?: number;
    vy?: number;
    vz?: number;
    /** default `ALIVE` */
    flags?: number;
}

/** A `slotCount * 64`-byte table with only the given slots set; every other slot is all zero (dead). */
export function table(slotCount: number, slots: readonly SynthSlot[]): Uint8Array {
    const words = new Int32Array(slotCount * SLOT_WORDS);
    for (const s of slots) {
        const o = s.slot * SLOT_WORDS;
        words[o + WORD.pos_x_um] = s.x;
        words[o + WORD.pos_y_um] = s.y;
        words[o + WORD.pos_z_um] = s.z;
        words[o + WORD.vel_x_mm_s] = s.vx ?? 0;
        words[o + WORD.vel_y_mm_s] = s.vy ?? 0;
        words[o + WORD.vel_z_mm_s] = s.vz ?? 0;
        words[o + WORD.health] = 3;
        words[o + WORD.type_anim] = (s.type & 0xffff) | ((s.anim ?? 0) << 16);
        words[o + WORD.state_flags] = s.flags ?? ALIVE;
        words[o + WORD.owner_player_id] = 1;
    }
    return new Uint8Array(words.buffer);
}

/**
 * Position `(x, y, z)` in micrometres at the centre of the opening view (zoo-design.md §8.8): the camera's centre,
 * the summit at `Z_CRUISE`, which the eye (10 m out at azimuth 90° and elevation 12°) looks straight at.
 */
export const VIEW_CENTER = { x: 0, y: 0, z: CONSTS.Z_CRUISE } as const;
