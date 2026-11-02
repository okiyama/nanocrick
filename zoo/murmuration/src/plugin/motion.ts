// Presentation-side motion helpers whose formulas the bird vertex function repeats (zoo-design.md §8.2).
// @spec NC-ZOO-VIEW-005

/** Wing-flap angular rate, radians per presentation second. */
export const FLAP_RATE = 7;

/** `fract(slot × 0.618033988749895)`: the per-slot hash the shaders use for phases. */
export function hash01(slot: number): number {
    const h = slot * 0.618033988749895;
    return h - Math.floor(h);
}

/**
 * The wing-flap phase of bird `slot` at presentation time `timeSeconds`: `FLAP_RATE × time + 2π × hash01(slot)`.
 * It depends on time and the slot only. A phase of the form `time × f(speed)` has a sensitivity to speed of
 * `time × f'(speed)`, unbounded in time, so a wobble in the interpolated speed flips the wings after a few seconds.
 */
export function flapPhase(timeSeconds: number, slot: number): number {
    return FLAP_RATE * timeSeconds + 2 * Math.PI * hash01(slot);
}
