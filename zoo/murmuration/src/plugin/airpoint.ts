// The pointer's air point (zoo-design.md §8.3).
// @spec NC-ZOO-VIEW-008
import type { AirPoint } from "../host/protocol";

export type { AirPoint };

/** A camera ray in render coordinates (metres, `y` up): `dir` is unit length. */
export interface AirRay {
    origin: readonly [number, number, number];
    dir: readonly [number, number, number];
}

/** The rule constants the air point needs, in micrometres (from `nz_consts_json`, never hand-written). */
export interface AirConsts {
    W: number;
    Z_MAX: number;
    Z_AIR: number;
}

/** The distance along a ray (metres) at which an air point is taken when the plane `z = Z_AIR` is not nearer. */
export const AIR_REACH_M = 30;
/** The margin (micrometres) the air point keeps from the world's walls, its ceiling and the ground. */
export const AIR_MARGIN_UM = 1_000_000;
const UM_PER_M = 1e6;

const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v));

/**
 * The air point `g` of a camera ray: at distance `s` along the ray, `s` being the distance to the plane
 * `z = Z_AIR` when the plane lies ahead of the eye along the ray (a positive signed distance, whether the ray
 * climbs to it or descends to it), capped at `30 m`, and `30 m` otherwise, converted to micrometres (truncating), clamped
 * horizontally to `[-W + 1 m, W - 1 m]` and vertically to `[groundZ(x, y) + 1 m, Z_MAX - 1 m]`.
 * `groundZ(x, y)` is the module's `nz_ground_z` (micrometres in, micrometres out).
 */
export function airPoint(
    ray: AirRay,
    groundZ: (xUm: number, yUm: number) => number,
    consts: AirConsts,
): AirPoint {
    const [ox, oy, oz] = ray.origin;
    const [dx, dy, dz] = ray.dir;
    const plane = dy !== 0 ? (consts.Z_AIR / UM_PER_M - oy) / dy : Number.POSITIVE_INFINITY;
    const s = plane > 0 ? Math.min(plane, AIR_REACH_M) : AIR_REACH_M;
    // render (x, y, z) is simulation (x, z, -y)
    const point = {
        x: Math.trunc((ox + s * dx) * UM_PER_M),
        y: Math.trunc(-(oz + s * dz) * UM_PER_M),
        z: Math.trunc((oy + s * dy) * UM_PER_M),
    };
    return clampAirPoint(point, groundZ, consts);
}

/**
 * The air point's clamp: `point` (micrometres) clamped horizontally to `[-W + 1 m, W - 1 m]` on both axes and vertically to
 * `[groundZ(x, y) + 1 m, Z_MAX - 1 m]`, the ground taken at the clamped `x` and `y`; a negative zero becomes a zero.
 * `airPoint` ends in it, and so does everything else the page places the way an air point is placed (the lever family of
 * zoo-design.md §8.10). Only `W` and `Z_MAX` of the constants are read.
 */
export function clampAirPoint(
    point: AirPoint,
    groundZ: (xUm: number, yUm: number) => number,
    consts: Pick<AirConsts, "W" | "Z_MAX">,
): AirPoint {
    const horizontal = consts.W - AIR_MARGIN_UM;
    // `+ 0` turns a negative zero into a zero
    const x = clamp(point.x, -horizontal, horizontal) + 0;
    const y = clamp(point.y, -horizontal, horizontal) + 0;
    const z = clamp(point.z, groundZ(x, y) + AIR_MARGIN_UM, consts.Z_MAX - AIR_MARGIN_UM) + 0;
    return { x, y, z };
}
