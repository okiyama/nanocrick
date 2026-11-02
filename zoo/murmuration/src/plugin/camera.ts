// The orbit camera's pure math (zoo-design.md §8.8): a smoothed centre and spread that lag the flock, and the eye
// that circles the centre. No GPU, no module: positions are render coordinates (metres, `y` up).
// @spec NC-ZOO-VIEW-020, NC-ZOO-VIEW-021
import type { Resource } from "@dylanebert/shallot";
import type { FlockStats } from "../sim/module";

export type { FlockStats };
export type Vec3 = [number, number, number];

/** Time constant of the smoothed centre, seconds. */
export const CENTRE_TAU_S = 2.5;
/** Time constant of the smoothed spread, seconds. */
export const SPREAD_TAU_S = 5;
/** Elevation of the eye above the centre, degrees. */
export const ELEVATION_DEG = 12;
/** Vertical field of view, degrees. */
export const FOV_DEG = 50;
/** The distance is this many smoothed spreads, clamped to `[DISTANCE_MIN_M, DISTANCE_MAX_M]`. */
export const DISTANCE_PER_SPREAD = 5;
export const DISTANCE_MIN_M = 10;
export const DISTANCE_MAX_M = 26;
/** Azimuth of the eye at time 0, degrees: the sun is behind the camera. */
export const AZIMUTH_START_DEG = 90;
/** Seconds per revolution. */
export const ORBIT_PERIOD_S = 180;
/** The eye stays at least this far (metres) above the ground below it. */
export const GROUND_CLEARANCE_M = 1.5;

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

/**
 * The ground height in metres below a render position `(x, z)` for the eye's lift: the position goes to the module as
 * simulation `(x, −z)` in micrometres, truncated toward zero and clamped to `[−limitUm, limitUm]` (the meadow quad),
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
    /** The point looked at: the smoothed centre. */
    centre: Vec3;
    up: Vec3;
    /** Vertical field of view, degrees. */
    fov: number;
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
 * The smoothed centre and spread of the orbit camera, their targets, and the eye they imply.
 * @spec NC-ZOO-VIEW-020, NC-ZOO-VIEW-021
 */
export class CameraRig {
    centre: Vec3;
    spread: number;
    centreTarget: Vec3;
    spreadTarget: number;

    /** The smoothed values and the targets all start at `centre` and `spread`. */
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
     * Move the smoothed centre (tau 2.5 s) and spread (tau 5 s) toward their targets by `dt` seconds, then place the
     * eye at presentation time `time`: `c + d × (cos 12° cos φ, sin 12°, cos 12° sin φ)` with `d = clamp(5 r_s, 7, 26)`
     * and `φ = 90° + 360° × time / 180 s`, lifted to at least `groundAt(x, z) + 1.5 m` (`groundAt` takes the eye's
     * horizontal render position and returns the ground height in metres), looking at `c`, `+y` up.
     */
    advance(dt: number, time: number, groundAt: (x: number, z: number) => number): CameraPose {
        this.centre = [
            lag(this.centre[0], this.centreTarget[0], dt, CENTRE_TAU_S),
            lag(this.centre[1], this.centreTarget[1], dt, CENTRE_TAU_S),
            lag(this.centre[2], this.centreTarget[2], dt, CENTRE_TAU_S),
        ];
        this.spread = lag(this.spread, this.spreadTarget, dt, SPREAD_TAU_S);
        const distance = clamp(DISTANCE_PER_SPREAD * this.spread, DISTANCE_MIN_M, DISTANCE_MAX_M);
        const azimuth = AZIMUTH_START_DEG * DEG + (2 * Math.PI * time) / ORBIT_PERIOD_S;
        const level = Math.cos(ELEVATION_DEG * DEG);
        const x = this.centre[0] + distance * level * Math.cos(azimuth);
        const z = this.centre[2] + distance * level * Math.sin(azimuth);
        const y = Math.max(this.centre[1] + distance * Math.sin(ELEVATION_DEG * DEG), groundAt(x, z) + GROUND_CLEARANCE_M);
        return { eye: [x, y, z], centre: [...this.centre], up: [0, 1, 0], fov: FOV_DEG };
    }
}

export interface CameraViewValue {
    /** The orbit camera's smoothed centre and spread and their targets; created with the scene. */
    rig: CameraRig | undefined;
}

/** The orbit camera's state (zoo-design.md §8.8). The upload system feeds its targets; no input reaches it. */
export const CameraView: Resource<CameraViewValue> = {
    create: () => ({ rig: undefined }),
};
