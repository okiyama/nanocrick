// Presentation-side motion helpers whose formulas the bird and bug vertex functions repeat (zoo-design.md §8.2), and the
// per-species tables of those shaders. Nothing here is state: it is a function of the slot, the species and the
// presentation time.
// @spec NC-ZOO-VIEW-005, NC-ZOO-VIEW-017, NC-ZOO-VIEW-018

/** Four per-species entries: index `anim_state & 3`. */
export type Species4 = readonly [number, number, number, number];

/** Bird wing-flap angular rates, radians per presentation second, by species: starling, swift, finch, gull. */
export const FLAP_RATE_S: Species4 = [7, 9, 10, 4];
/** The starling's rate (species 0): the default of {@link flapPhase}. */
export const FLAP_RATE: number = FLAP_RATE_S[0];
/** Bug wing-flap angular rates by species: butterfly, dragonfly, firefly, bee. */
export const BUG_FLAP_RATE_S: Species4 = [12, 25, 9, 30];

/** Uniform scale of a boid by species, relative to a starling: starling, swift, finch, gull. */
export const BIRD_SCALE_S: Species4 = [1, 0.8, 0.7, 1.5];
/** Uniform scale of a hunter (`PREDATOR`, `anim_state 0`) and of a harrier (`anim_state 1`), relative to a starling. */
export const HUNTER_SCALE = 3;
export const HARRIER_SCALE = 2.5;
/**
 * Wing proportions of a boid by species, relative to the mesh as drawn: the swift's wings are long and narrow, the gull's
 * wide. The shader scales the wing part of the mesh (`u = 1`) by these in span (`z`) and chord (`x`).
 */
export const BIRD_WING_SPAN_S: Species4 = [1, 1.4, 0.9, 1.15];
export const BIRD_WING_CHORD_S: Species4 = [1, 0.65, 1, 1.4];

/**
 * The paper bugs' dimensions in metres by species (butterfly, dragonfly, firefly, bee): body length, wingspan and wing
 * chord. They are paper-garden sized so that they read from the camera's distance: a butterfly spans about 0.3 m, a
 * dragonfly is about 0.35 m long, a firefly and a bee about 0.12 m.
 */
export const BUG_LENGTH_M: Species4 = [0.13, 0.35, 0.12, 0.12];
export const BUG_SPAN_M: Species4 = [0.3, 0.3, 0.1, 0.12];
export const BUG_CHORD_M: Species4 = [0.12, 0.05, 0.035, 0.04];
/** Body thickness relative to its length. */
export const BUG_THICKNESS_S: Species4 = [0.9, 0.35, 1.9, 1.4];
/** How far a wing tip travels in a flap, as a fraction of the half-span: a butterfly's deep, a dragonfly's fast and shallow. */
export const BUG_FLAP_AMPLITUDE_S: Species4 = [0.9, 0.2, 0.6, 0.5];

const MAX_BANK = (50 * Math.PI) / 180;
/** Standard gravity, m/s²: a coordinated turn banks by `atan(a_lat / g)`. */
const G = 9.81;
/** The seconds between two tables (`TICK_MS`), the span of the acceleration between them. */
const TABLE_S = 0.05;

/** `fract(slot × 0.618033988749895)`: the per-slot hash the shaders use for phases. */
export function hash01(slot: number): number {
    const h = slot * 0.618033988749895;
    return h - Math.floor(h);
}

/**
 * The wing-flap phase of bird `slot` of `species` (the low two bits of `anim_state`) at presentation time `timeSeconds`:
 * `FLAP_RATE_S[species] × time + 2π × hash01(slot)`. It depends on time, the species and the slot only. A phase of the form
 * `time × f(speed)` has a sensitivity to speed of `time × f'(speed)`, unbounded in time, so a wobble in the interpolated
 * speed flips the wings after a few seconds.
 */
export function flapPhase(timeSeconds: number, slot: number, species = 0): number {
    return FLAP_RATE_S[species & 3]! * timeSeconds + 2 * Math.PI * hash01(slot);
}

/** The wing-flap phase of bug `slot` of `species`: the same rule at the bugs' rates. */
export function bugFlapPhase(timeSeconds: number, slot: number, species: number): number {
    return BUG_FLAP_RATE_S[species & 3]! * timeSeconds + 2 * Math.PI * hash01(slot);
}

/** `e^(−5 × fract(1.2 × time))`: the presentation metronome at 72 beats per minute, jumping to 1 on each beat and decaying over it. */
export function beat(timeSeconds: number): number {
    const x = 1.2 * timeSeconds;
    return Math.exp(-5 * (x - Math.floor(x)));
}

/** A firefly's emissive pulse: `night × (0.5 + 0.5 × sin(1.5 × time + 2π × hash01(slot)))^4`. */
export function fireflyPulse(timeSeconds: number, slot: number, night: number): number {
    return night * (0.5 + 0.5 * Math.sin(1.5 * timeSeconds + 2 * Math.PI * hash01(slot))) ** 4;
}

/**
 * The cubic Hermite curve from `p0` to `p1` with tangents `m0`, `m1` (the positions' unit per tick) at `alpha ∈ [0, 1]`:
 * `(2α³ − 3α² + 1) p0 + (α³ − 2α² + α) m0 + (−2α³ + 3α²) p1 + (α³ − α²) m1`. The stored velocity of a slot in mm/s is a
 * tangent of `v × 5e-5` metres per tick.
 */
export function hermite(p0: number, m0: number, p1: number, m1: number, alpha: number): number {
    const a2 = alpha * alpha;
    const a3 = a2 * alpha;
    return (2 * a3 - 3 * a2 + 1) * p0 + (a3 - 2 * a2 + alpha) * m0 + (-2 * a3 + 3 * a2) * p1 + (a3 - a2) * m1;
}

export type Vec3 = readonly [number, number, number];

/** `(v_1 − v_0) / 0.05 s` in m/s² for two velocities in mm/s. */
export function accelerationOf(v0: Vec3, v1: Vec3): [number, number, number] {
    const k = 1e-3 / TABLE_S;
    return [(v1[0] - v0[0]) * k, (v1[1] - v0[1]) * k, (v1[2] - v0[2]) * k];
}

/**
 * The roll of a bird flying along `heading` under `acceleration` (m/s²), both in render coordinates (`y` up): `atan(a_lat / 9.81)`
 * clamped to ±50°, with `a_lat` the component of the acceleration perpendicular to the heading in the horizontal plane. Positive
 * is a roll to the bird's right (`heading × up`). A heading within about 3° of the vertical has no horizontal plane to turn in.
 */
export function bankAngle(heading: Vec3, acceleration: Vec3): number {
    const length = Math.hypot(heading[0], heading[1], heading[2]);
    if (length === 0) return 0;
    const [hx, , hz] = [heading[0] / length, heading[1] / length, heading[2] / length];
    const horizontal = Math.hypot(hx, hz);
    if (horizontal <= 0.05) return 0;
    const lateral = (acceleration[0] * -hz + acceleration[2] * hx) / horizontal;
    return Math.max(-MAX_BANK, Math.min(MAX_BANK, Math.atan(lateral / G)));
}
