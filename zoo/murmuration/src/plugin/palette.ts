// The bird colour palette schedule (zoo-design.md §8.2 "Colour"). Phase 5 stub.
// @spec NC-ZOO-VIEW-017

export type Rgb = readonly [number, number, number];

export interface Palette {
    name: string;
    /** Four colours, linear RGB components in `[0, 1]`, sampled as a cyclic gradient. */
    colors: readonly [Rgb, Rgb, Rgb, Rgb];
}

/** The eight curated palettes, in schedule order: sunset, aurora, flamingo, ocean, citrus, candy, meadow, twilight. */
export const PALETTES: readonly Palette[] = [];

export interface Schedule {
    /** Indices into {@link PALETTES}. */
    from: number;
    to: number;
    /** Crossfade position in `[0, 1]`: `0` shows `from`, `1` shows `to`. */
    blend: number;
}

/** The palette schedule at presentation time `timeSeconds`. */
export function scheduleAt(_timeSeconds: number): Schedule {
    throw new Error("not implemented: scheduleAt (NC-ZOO-VIEW-017)");
}

/** The gradient phase of bird `slot`: `fract(slot × 0.618033988749895) + 0.6 × speed / 3000 + time / 90`. */
export function phaseOf(_slot: number, _speedMmS: number, _timeSeconds: number): number {
    throw new Error("not implemented: phaseOf (NC-ZOO-VIEW-017)");
}
