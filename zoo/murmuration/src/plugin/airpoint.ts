// The pointer's air point (zoo-design.md §8.3). Phase 5 stub: the behaviour is implemented in Phase 6.
// @spec NC-ZOO-VIEW-008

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

/** A simulation position in integer micrometres: `x`, `y` horizontal, `z` altitude. */
export interface AirPoint {
    x: number;
    y: number;
    z: number;
}

/**
 * The air point `g` of a camera ray: at distance `s` along the ray, `s` being the distance to the plane
 * `z = Z_AIR` when the ray climbs and `30 m` otherwise (also the cap), converted to micrometres, clamped
 * horizontally to `[-W + 1 m, W - 1 m]` and vertically to `[groundZ(x, y) + 1 m, Z_MAX - 1 m]`.
 * `groundZ(x, y)` is the module's `nz_ground_z` (micrometres in, micrometres out).
 */
export function airPoint(
    _ray: AirRay,
    _groundZ: (xUm: number, yUm: number) => number,
    _consts: AirConsts,
): AirPoint {
    throw new Error("not implemented: airPoint (NC-ZOO-VIEW-008)");
}
