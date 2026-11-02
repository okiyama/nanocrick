// The orbit camera's pure math (zoo-design.md §8.8): an eased centre and spread that follow the flock the interest
// schedule names, and the eye that circles the centre. No GPU, no module: positions are render coordinates (metres, `y` up).
// @spec NC-ZOO-VIEW-020, NC-ZOO-VIEW-021
import type { Resource } from "@dylanebert/shallot";
import { ALL_BIRDS } from "../host/protocol";
import type { FlockStats } from "../sim/module";

export type { FlockStats };
export type Vec3 = [number, number, number];

/**
 * An ease: the time constant of the first-order lag runs from `slow` (seconds, arrived) to `fast` (seconds, `distance`
 * metres or more away), so a move starts briskly and settles ever more softly.
 */
export interface Ease {
    readonly fast: number;
    readonly slow: number;
    /** `D_EASE`, metres: the gap at which the time constant has reached `fast`. */
    readonly distance: number;
}
/** The eased centre: `τ_fast = 1.5 s`, `τ_slow = 8 s`, `D_EASE = 5 m`, on the vector distance. */
export const CENTRE_EASE: Ease = { fast: 1.5, slow: 8, distance: 5 };
/** The eased spread: `τ_fast = 2 s`, `τ_slow = 10 s`, `D_EASE = 3 m`. */
export const SPREAD_EASE: Ease = { fast: 2, slow: 10, distance: 3 };
/** Elevation of the eye above the centre, degrees: `12° + 6° × sin(2π × time / 420 s)`. */
export const ELEVATION_DEG = 12;
export const ELEVATION_SWING_DEG = 6;
export const ELEVATION_PERIOD_S = 420;
/** Vertical field of view, degrees. */
export const FOV_DEG = 50;
/** The distance is this many eased spreads, clamped to `[DISTANCE_MIN_M, DISTANCE_MAX_M]`. */
export const DISTANCE_PER_SPREAD = 5;
export const DISTANCE_MIN_M = 10;
export const DISTANCE_MAX_M = 30;
/** Azimuth of the eye at time 0, degrees: the sun is behind the camera. */
export const AZIMUTH_START_DEG = 90;
/** Seconds per revolution. */
export const ORBIT_PERIOD_S = 180;
/** The eye stays at least this far (metres) above the ground below it. */
export const GROUND_CLEARANCE_M = 1.5;

/** The interest schedule: seconds per segment, and the fewest birds a species needs to be followed. */
export const INTEREST_SEGMENT_S = 75;
export const MIN_FLOCK = 32;
/** The flocks named by the five flock statistics: species 0..3, then all birds (index {@link ALL_BIRDS}). */
export const FLOCK_NAMES = ["starlings", "swifts", "finches", "gulls", "all birds"] as const;
/** The ten-minute round, one entry per segment: all birds, starlings, all, swifts, all, finches, all, gulls. */
const INTEREST_ROUND = [ALL_BIRDS, 0, ALL_BIRDS, 1, ALL_BIRDS, 2, ALL_BIRDS, 3] as const;

const DEG = Math.PI / 180;
const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v));

/**
 * First-order lag: `x` moves toward `target` by `(target - x) × (1 - e^(-dt / tau))`. It starts at once, settles
 * softly (fast in, slow out), never overshoots, and composes exactly over any split of `dt`.
 * @spec NC-ZOO-VIEW-020
 */
export function lag(x: number, target: number, dt: number, tau: number): number {
    return x + (target - x) * (1 - Math.exp(-dt / tau));
}

/** `τ = τ_slow + (τ_fast − τ_slow) × clamp(gap / D_EASE, 0, 1)` for a remaining distance `gap`. @spec NC-ZOO-VIEW-020 */
export function easeTau(gap: number, ease: Ease): number {
    return ease.slow + (ease.fast - ease.slow) * clamp(gap / ease.distance, 0, 1);
}

/** A scalar eased toward `target` for `dt` seconds with the time constant of its gap. @spec NC-ZOO-VIEW-020 */
export function easeTo(x: number, target: number, dt: number, ease: Ease): number {
    return lag(x, target, dt, easeTau(Math.abs(target - x), ease));
}

/**
 * The centre eased toward `target` for `dt` seconds: one time constant for all three axes, from the vector distance, so the
 * centre travels along the straight line to its target. @spec NC-ZOO-VIEW-020
 */
export function easeCentre(x: Readonly<Vec3>, target: Readonly<Vec3>, dt: number): Vec3 {
    const tau = easeTau(Math.hypot(target[0] - x[0], target[1] - x[1], target[2] - x[2]), CENTRE_EASE);
    return [lag(x[0], target[0], dt, tau), lag(x[1], target[1], dt, tau), lag(x[2], target[2], dt, tau)];
}

/** The eye's elevation above the centre in degrees at presentation time `time`: it rises and dips over seven minutes. @spec NC-ZOO-VIEW-020 */
export function elevationDeg(time: number): number {
    return ELEVATION_DEG + ELEVATION_SWING_DEG * Math.sin((2 * Math.PI * time) / ELEVATION_PERIOD_S);
}

/** The eye's distance from the centre for an eased spread: `clamp(5 × r_s, 10 m, 30 m)`. @spec NC-ZOO-VIEW-020 */
export function orbitDistance(spread: number): number {
    return clamp(DISTANCE_PER_SPREAD * spread, DISTANCE_MIN_M, DISTANCE_MAX_M);
}

/**
 * The ground height in metres below a render position `(x, z)` for the eye's lift: the position goes to the module as
 * simulation `(x, −z)` in micrometres, truncated toward zero and clamped to `[−limitUm, limitUm]` (a safety clamp),
 * and `groundZ` is the module's `nz_ground_z`.
 * @spec NC-ZOO-VIEW-020
 */
export function eyeGround(groundZ: (xUm: number, yUm: number) => number, limitUm: number): (x: number, z: number) => number {
    return (x, z) => {
        const xUm = clamp(Math.trunc(x * 1e6), -limitUm, limitUm) + 0;
        const yUm = clamp(Math.trunc(-z * 1e6), -limitUm, limitUm) + 0;
        return groundZ(xUm, yUm) * 1e-6;
    };
}

/** Where to put the camera entity this frame. */
export interface CameraPose {
    eye: Vec3;
    /** The point looked at: the eased centre. */
    centre: Vec3;
    up: Vec3;
    /** Vertical field of view, degrees. */
    fov: number;
}

/** The flock the camera follows: its index into the five flock statistics (species 0..3, then all birds) and its name. */
export interface Following {
    index: number;
    name: (typeof FLOCK_NAMES)[number];
}

/**
 * The interest schedule: presentation time in segments of 75 s cycling all birds, starlings, all, swifts, all, finches,
 * all, gulls, where a species segment whose statistic counts fewer than 32 birds follows all birds instead.
 * @spec NC-ZOO-VIEW-021
 */
export function followedFlock(time: number, stats: readonly FlockStats[]): Following {
    const segment = Math.floor(time / INTEREST_SEGMENT_S);
    const scheduled = INTEREST_ROUND[((segment % INTEREST_ROUND.length) + INTEREST_ROUND.length) % INTEREST_ROUND.length]!;
    const index = scheduled !== ALL_BIRDS && (stats[scheduled]?.n ?? 0) < MIN_FLOCK ? ALL_BIRDS : scheduled;
    return { index, name: FLOCK_NAMES[index]! };
}

/**
 * The camera targets of a `nz_flock_stats` reading: the centroid in render metres `(x·1e-6, z·1e-6, −y·1e-6)` and
 * the root-mean-square radius in metres; `undefined` when no boid is alive (the targets then keep their values).
 * @spec NC-ZOO-VIEW-021
 */
export function flockTargets(stats: FlockStats): { centre: Vec3; spread: number } | undefined {
    if (stats.n <= 0) return undefined;
    return { centre: [stats.cx * 1e-6, stats.cz * 1e-6, -stats.cy * 1e-6], spread: stats.r * 1e-6 };
}

/**
 * The eased centre and spread of the orbit camera, their targets, and the eye they imply.
 * @spec NC-ZOO-VIEW-020, NC-ZOO-VIEW-021
 */
export class CameraRig {
    centre: Vec3;
    spread: number;
    centreTarget: Vec3;
    spreadTarget: number;

    /** The eased values and the targets all start at `centre` and `spread`. */
    constructor(centre: readonly [number, number, number], spread: number) {
        this.centre = [...centre];
        this.centreTarget = [...centre];
        this.spread = spread;
        this.spreadTarget = spread;
    }

    /** Take a flock reading: with a boid alive the targets become its centroid and radius, otherwise they stay. */
    observe(stats: FlockStats): void {
        const targets = flockTargets(stats);
        if (!targets) return;
        this.centreTarget = targets.centre;
        this.spreadTarget = targets.spread;
    }

    /**
     * Ease the centre (`τ` from 1.5 s to 8 s over 5 m) and the spread (2 s to 10 s over 3 m) toward their targets by `dt`
     * seconds, then place the eye at presentation time `time`: `c + d × (cos ε cos φ, sin ε, cos ε sin φ)` with
     * `d = clamp(5 r_s, 10, 30)`, `φ = 90° + 360° × time / 180 s` and `ε = 12° + 6° × sin(2π × time / 420 s)`, lifted to at
     * least `groundAt(x, z) + 1.5 m` (`groundAt` takes the eye's horizontal render position and returns the ground height in
     * metres), looking at `c`, `+y` up.
     */
    advance(dt: number, time: number, groundAt: (x: number, z: number) => number): CameraPose {
        this.centre = easeCentre(this.centre, this.centreTarget, dt);
        this.spread = easeTo(this.spread, this.spreadTarget, dt, SPREAD_EASE);
        const distance = orbitDistance(this.spread);
        const azimuth = AZIMUTH_START_DEG * DEG + (2 * Math.PI * time) / ORBIT_PERIOD_S;
        const elevation = elevationDeg(time) * DEG;
        const level = Math.cos(elevation);
        const x = this.centre[0] + distance * level * Math.cos(azimuth);
        const z = this.centre[2] + distance * level * Math.sin(azimuth);
        const y = Math.max(this.centre[1] + distance * Math.sin(elevation), groundAt(x, z) + GROUND_CLEARANCE_M);
        return { eye: [x, y, z], centre: [...this.centre], up: [0, 1, 0], fov: FOV_DEG };
    }
}

export interface CameraViewValue {
    /** The orbit camera's eased centre and spread and their targets; created with the scene. */
    rig: CameraRig | undefined;
    /** The flock the interest schedule last named (the HUD shows its name): all birds until the first table. */
    following: Following;
}

/** The orbit camera's state (zoo-design.md §8.8). The upload system feeds its targets; no input reaches it. */
export const CameraView: Resource<CameraViewValue> = {
    create: () => ({ rig: undefined, following: { index: ALL_BIRDS, name: "all birds" } }),
};
