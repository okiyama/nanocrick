// The record and the lever of the fan of futures (zoo-design.md §8.10). Plain data: structured-cloneable, no DOM, no GPU.
// @spec NC-ZOO-VIEW-029

/**
 * A *record*: the argument list of `nz_encode_command` without `target_tick` (`PageModule.encodeCommand` takes the same
 * fields), so the live sim server can encode and ingest the record a fork server ran, unchanged. Positions in micrometres,
 * velocities in mm/s.
 */
export interface LeverRecord {
    /** `category_code` (`Cmd` of `src/sim/module.ts`: `1` SPAWN, `2` SET_VELOCITY, `3` DAMAGE, `4` DESPAWN, `5` ABILITY, `6` SET_ROTATION). */
    kind: number;
    /** `domain_id`: the subject entity's slot. */
    domain: number;
    /** `target_entity`: the target entity's slot. */
    target: number;
    player: number;
    x: number;
    y: number;
    z: number;
    vx: number;
    vy: number;
    vz: number;
    /** `amount`: the health of a spawned entity. */
    amount: number;
    entityType: number;
    /** `anim_state`: the species of a spawned entity (a predator with `0` is a hunter). */
    anim: number;
}

/**
 * A *lever*: one record or none. `entry` is the entry of the family (`0..47`) the record is, `undefined` for the baseline,
 * which carries no record; a future is identified by its entry.
 */
export interface Lever {
    entry: number | undefined;
    record: LeverRecord | undefined;
}
