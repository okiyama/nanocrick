// The bird colour palette schedule (zoo-design.md §8.2 "Colour").
// @spec NC-ZOO-VIEW-017
import { CONSTS } from "../sim/consts";

export type Rgb = readonly [number, number, number];

export interface Palette {
    name: string;
    /** Four colours, linear RGB components in `[0, 1]`, sampled as a cyclic gradient. */
    colors: readonly [Rgb, Rgb, Rgb, Rgb];
}

/** sRGB `0xRRGGBB` to linear RGB components. */
function linear(hex: number): Rgb {
    const channel = (shift: number) => {
        const c = ((hex >> shift) & 255) / 255;
        return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
    };
    return [channel(16), channel(8), channel(0)];
}

const palette = (name: string, a: number, b: number, c: number, d: number): Palette => ({
    name,
    colors: [linear(a), linear(b), linear(c), linear(d)],
});

/** The eight curated palettes, in schedule order: sunset, aurora, flamingo, ocean, citrus, candy, meadow, twilight. */
export const PALETTES: readonly Palette[] = [
    palette("sunset", 0xff6f61, 0xffb74d, 0xc8a2e8, 0xe8588a),
    palette("aurora", 0x1ecbb3, 0x7b4fe0, 0x6cf5b0, 0x3a7bd5),
    palette("flamingo", 0xff5c8a, 0xff9eb5, 0xffc1a8, 0xd63f7a),
    palette("ocean", 0x0fa3b1, 0x3d8bfd, 0x7ad7f0, 0x1b5e9b),
    palette("citrus", 0xffd23f, 0xff9f1c, 0xa7d129, 0xf4511e),
    palette("candy", 0xff6fb5, 0x7ad7ff, 0xffe66d, 0xb88cff),
    palette("meadow", 0x7bc74d, 0xf2d95c, 0x3fa796, 0xe8845c),
    palette("twilight", 0x5b4b9a, 0xe56b9b, 0xffa45c, 0x2d3e7a),
];

/** Seconds a palette holds before the next one takes over. */
export const PERIOD_S = 45;
/** Seconds the crossfade into a new palette lasts, at the start of each period `k ≥ 1`. */
export const FADE_S = 12;

export interface Schedule {
    /** Indices into {@link PALETTES}. */
    from: number;
    to: number;
    /** Crossfade position in `[0, 1]`: `0` shows `from`, `1` shows `to`. */
    blend: number;
}

/**
 * The palette schedule at presentation time `timeSeconds`: period `k = floor(t / 45)` shows palette
 * `k mod 8`; during the first 12 s of every period `k ≥ 1` palette `k − 1` crossfades linearly into it.
 */
export function scheduleAt(timeSeconds: number): Schedule {
    const k = Math.max(0, Math.floor(timeSeconds / PERIOD_S));
    const into = timeSeconds - k * PERIOD_S;
    const to = k % PALETTES.length;
    if (k >= 1 && into < FADE_S) return { from: (k - 1) % PALETTES.length, to, blend: Math.max(0, into / FADE_S) };
    return { from: to, to, blend: 0 };
}

/** The palette with the greater weight in a schedule (the later one at an even split). */
export function dominant(schedule: Schedule): Palette {
    return PALETTES[schedule.blend < 0.5 ? schedule.from : schedule.to]!;
}

/**
 * The gradient phase of bird `slot` of `species` (the low two bits of `anim_state`) at a `beat` envelope of `0 … 1`:
 * `fract(slot × 0.618033988749895) + 0.3 × speed / V_MAX + time / 90 + species / 4 + 0.015 × beat` (`speed` in mm/s,
 * `V_MAX` the module's constant, `time` in seconds); the gradient is cyclic, so only the fractional part matters. Each
 * species sits a quarter turn further along it.
 */
export function phaseOf(slot: number, speedMmS: number, timeSeconds: number, species = 0, beat = 0): number {
    const hash = slot * 0.618033988749895;
    return hash - Math.floor(hash) + (0.3 * speedMmS) / CONSTS.V_MAX + timeSeconds / 90 + (species & 3) / 4 + 0.015 * beat;
}

const luma = (c: Rgb) => 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
const mix = (a: Rgb, b: Rgb, t: number): Rgb => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];

/** A schedule resolved to colours: the blended four, and the blend's darkest (predators) and brightest (not bound by any material). */
export interface BlendedPalette {
    name: string;
    colors: readonly [Rgb, Rgb, Rgb, Rgb];
    dark: Rgb;
    bright: Rgb;
}

export function blended(schedule: Schedule): BlendedPalette {
    const a = PALETTES[schedule.from]!.colors;
    const b = PALETTES[schedule.to]!.colors;
    const colors = a.map((c, i) => mix(c, b[i]!, schedule.blend)) as unknown as BlendedPalette["colors"];
    const byLuma = [...colors].sort((x, y) => luma(x) - luma(y));
    return { name: dominant(schedule).name, colors, dark: byLuma[0]!, bright: byLuma[3]! };
}
