// Presentation-only park geometry (zoo-design.md §8.8). Phase 5 stub.
// @spec NC-ZOO-VIEW-019

/** Hill grid cells per side; the vertex grid is `HILL_SEGMENTS + 1` per side. */
export const HILL_SEGMENTS = 96;

export interface HillMesh {
    /** Shallot mesh vertices, stride 8 floats (`x, y, z, u, nx, ny, nz, v`) in render coordinates (metres). */
    vertices: Float32Array;
    indices: Uint32Array;
    /** The `97 × 97` sampled vertex heights in metres, row-major `heights[j * 97 + i]`: `i` along sim `x`, `j` along sim `y`, both from `-W` to `W`. */
    heights: Float32Array;
}

/** The hill mesh over `[-W, W]²`, vertex heights taken from `groundZ` (the module's `nz_ground_z`, micrometres). */
export function buildHill(_groundZ: (xUm: number, yUm: number) => number, _halfWorldUm: number): HillMesh {
    throw new Error("not implemented: buildHill (NC-ZOO-VIEW-019)");
}

/**
 * `count` flower positions in render coordinates (metres), flat `x, y, z` triples, placed by a seeded hash
 * over `[-W, W]²` at the height `groundZ` gives, denser on the hill, never within `2 m` of the summit.
 */
export function placeFlowers(
    _groundZ: (xUm: number, yUm: number) => number,
    _consts: { W: number; H_HILL: number; R_HILL: number },
    _count: number,
): Float32Array {
    throw new Error("not implemented: placeFlowers (NC-ZOO-VIEW-019)");
}

/** The petal sway offset in metres: `sin(time × 1.3 + hash) × 3 cm`. */
export function swayOffset(_timeSeconds: number, _hash: number): number {
    throw new Error("not implemented: swayOffset (NC-ZOO-VIEW-019)");
}
