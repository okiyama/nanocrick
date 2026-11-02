// Presentation-only park geometry (zoo-design.md §8.8).
// @spec NC-ZOO-VIEW-019
import { type Rgb, sequence, Soup, type V3 } from "./mesh";

/** Hill grid cells per side; the vertex grid is `HILL_SEGMENTS + 1` per side. */
export const HILL_SEGMENTS = 96;
/** Flowers are kept at least this far (metres) from the summit. */
export const SUMMIT_CLEARANCE_M = 2.1;
/** Fraction of the flowers placed on the hill; the rest are spread over the whole park. */
const HILL_SHARE = 0.7;
/** The hill ring the dense flowers are drawn from extends this far past `R_HILL`, as a factor. */
const HILL_REACH = 1.15;
const UM = 1e-6;

type GroundZ = (xUm: number, yUm: number) => number;

export interface HillMesh {
    /** Shallot mesh vertices, stride 8 floats (`x, y, z, u, nx, ny, nz, v`) in render coordinates (metres). */
    vertices: Float32Array;
    indices: Uint32Array;
    /** RGBA per vertex: the grass gradient and speckle. */
    colors: Float32Array;
    /** The `97 × 97` sampled vertex heights in metres, row-major `heights[j * 97 + i]`: `i` along sim `x`, `j` along sim `y`, both from `-W` to `W`. */
    heights: Float32Array;
}

// sRGB grass colours, summit to base; converted to linear below
const GRASS_TOP: Rgb = [0.74, 0.88, 0.36];
const GRASS_BASE: Rgb = [0.16, 0.52, 0.22];
const srgb = (c: number) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);

/** The base grass colour (linear RGB) the hill's gradient ends in at its foot, and the meadow quad's colour. */
export const GRASS_BASE_LINEAR: Rgb = [srgb(GRASS_BASE[0]), srgb(GRASS_BASE[1]), srgb(GRASS_BASE[2])];

/** How far (metres) the meadow quad lies below ground level. */
export const MEADOW_DEPTH_M = 0.02;

/**
 * The meadow: a flat quad over `[-halfWorldUm, halfWorldUm]²` (the caller passes `64 W`) at {@link MEADOW_DEPTH_M} below
 * ground level, facing up, in the base grass colour, so an orbit that leaves the world box still sees ground to the fog.
 * Shallot mesh layout (stride 8 floats), render coordinates (metres).
 */
export function meadowMesh(halfWorldUm: number): { vertices: Float32Array; indices: Uint32Array; color: Float32Array } {
    const h = halfWorldUm * UM;
    const y = -MEADOW_DEPTH_M;
    const corners: V3[] = [[-h, y, h], [h, y, h], [h, y, -h], [-h, y, -h]]; // counter-clockwise seen from above
    const vertices = new Float32Array(4 * 8);
    const color = new Float32Array(4 * 4);
    corners.forEach((c, i) => {
        vertices.set([c[0], c[1], c[2], 0, 0, 1, 0, 0], i * 8);
        color.set([...GRASS_BASE_LINEAR, 1], i * 4);
    });
    return { vertices, indices: new Uint32Array([0, 1, 2, 0, 2, 3]), color };
}

/** Sun elevation, degrees: a summer afternoon. */
export const SUN_ELEVATION_DEG = 55;

/** The unit direction toward the sun in render coordinates: elevation 55° over world `−y` (render `+z`). */
export function sunToward(): [number, number, number] {
    const e = (SUN_ELEVATION_DEG * Math.PI) / 180;
    return [0, Math.sin(e), Math.cos(e)];
}

/** The hill mesh over `[-W, W]²`, vertex heights taken from `groundZ` (the module's `nz_ground_z`, micrometres). */
export function buildHill(groundZ: GroundZ, halfWorldUm: number): HillMesh {
    const n = HILL_SEGMENTS + 1;
    const cell = (2 * halfWorldUm) / HILL_SEGMENTS;
    const coordinate = (i: number) => Math.round(-halfWorldUm + i * cell);
    const heights = new Float32Array(n * n);
    let summit = 0;
    for (let j = 0; j < n; j++)
        for (let i = 0; i < n; i++) {
            const h = groundZ(coordinate(i), coordinate(j)) * UM;
            heights[j * n + i] = h;
            summit = Math.max(summit, h);
        }
    const point = (i: number, j: number): V3 => [coordinate(i) * UM, heights[j * n + i]!, -coordinate(j) * UM];

    const rand = sequence(0x9a55);
    const vertices: number[] = [];
    const colors: number[] = [];
    const indices: number[] = [];
    const face = (a: V3, b: V3, c: V3, shade: number) => {
        let [p, q, r] = [a, b, c];
        let nx = (q[1] - p[1]) * (r[2] - p[2]) - (q[2] - p[2]) * (r[1] - p[1]);
        let ny = (q[2] - p[2]) * (r[0] - p[0]) - (q[0] - p[0]) * (r[2] - p[2]);
        let nz = (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
        if (ny < 0) {
            [q, r] = [r, q];
            nx = -nx;
            ny = -ny;
            nz = -nz;
        }
        const len = Math.hypot(nx, ny, nz) || 1;
        for (const v of [p, q, r]) {
            indices.push(vertices.length / 8);
            vertices.push(v[0], v[1], v[2], 0, nx / len, ny / len, nz / len, 0);
            const t = summit > 0 ? Math.min(1, Math.max(0, v[1] / summit)) : 0;
            colors.push(
                srgb((GRASS_BASE[0] + (GRASS_TOP[0] - GRASS_BASE[0]) * t) * shade),
                srgb((GRASS_BASE[1] + (GRASS_TOP[1] - GRASS_BASE[1]) * t) * shade),
                srgb((GRASS_BASE[2] + (GRASS_TOP[2] - GRASS_BASE[2]) * t) * shade),
                1,
            );
        }
    };
    for (let j = 0; j < HILL_SEGMENTS; j++)
        for (let i = 0; i < HILL_SEGMENTS; i++) {
            const a = point(i, j);
            const b = point(i + 1, j);
            const c = point(i, j + 1);
            const d = point(i + 1, j + 1);
            // the diagonal alternates so the facets show no grain
            const split = (i + j) % 2 === 0;
            // hash-based speckle: a few facets are lighter or darker, a few tinted yellower
            const speckle = () => {
                const r = rand();
                return r < 0.12 ? 0.82 : r > 0.9 ? 1.16 : 0.94 + 0.12 * rand();
            };
            if (split) {
                face(a, b, d, speckle());
                face(a, d, c, speckle());
            } else {
                face(a, b, c, speckle());
                face(b, d, c, speckle());
            }
        }
    return {
        vertices: new Float32Array(vertices),
        indices: new Uint32Array(indices),
        colors: new Float32Array(colors),
        heights,
    };
}

/**
 * `count` flower positions in render coordinates (metres), flat `x, y, z` triples, placed by a seeded hash
 * over `[-W, W]²` at the height `groundZ` gives, denser on the hill, never within `2 m` of the summit.
 */
export function placeFlowers(
    groundZ: GroundZ,
    consts: { W: number; H_HILL: number; R_HILL: number },
    count: number,
): Float32Array {
    const out = new Float32Array(count * 3);
    const rand = sequence(0xf10e5);
    const summit = consts.H_HILL * UM;
    for (let n = 0; n < count; ) {
        let x: number;
        let y: number;
        if (rand() < HILL_SHARE) {
            // uniform over the disc of the hill and its apron
            const r = Math.sqrt(rand()) * consts.R_HILL * HILL_REACH;
            const a = rand() * Math.PI * 2;
            x = Math.round(Math.cos(a) * r);
            y = Math.round(Math.sin(a) * r);
        } else {
            x = Math.round((rand() * 2 - 1) * consts.W);
            y = Math.round((rand() * 2 - 1) * consts.W);
        }
        if (Math.abs(x) > consts.W || Math.abs(y) > consts.W) continue;
        const height = groundZ(x, y) * UM;
        if (Math.hypot(x * UM, height - summit, y * UM) < SUMMIT_CLEARANCE_M) continue;
        out[3 * n] = x * UM;
        out[3 * n + 1] = height;
        out[3 * n + 2] = -y * UM;
        n++;
    }
    return out;
}

/** The petal sway offset in metres: `sin(time × 1.3 + hash) × 3 cm`. */
export function swayOffset(timeSeconds: number, hash: number): number {
    return Math.sin(timeSeconds * 1.3 + hash) * 0.03;
}

const CHECKS = 8;
export const BLANKET_SIDE_M = 1.6;
const RED: Rgb = [0.78, 0.12, 0.1];
const CREAM: Rgb = [0.95, 0.88, 0.7];

/**
 * The picnic blanket: `1.6 m` square of alternating red and cream quads, centred on the origin, lying `lift`
 * metres above the ground, which it follows (`groundZ` sampled at its corners, heights relative to the summit).
 */
export function blanketMesh(groundZ: GroundZ, lift = 0.015): { vertices: Float32Array; indices: Uint32Array; color: Float32Array } {
    const half = BLANKET_SIDE_M / 2;
    const step = BLANKET_SIDE_M / CHECKS;
    const summit = groundZ(0, 0) * UM;
    const corner = (i: number, j: number): V3 => {
        const x = -half + i * step;
        const y = -half + j * step; // simulation y
        return [x, groundZ(Math.round(x / UM), Math.round(y / UM)) * UM - summit + lift, -y];
    };
    const soup = new Soup();
    for (let j = 0; j < CHECKS; j++)
        for (let i = 0; i < CHECKS; i++) {
            const color = (i + j) % 2 === 0 ? RED : CREAM;
            const a = corner(i, j);
            const b = corner(i + 1, j);
            const c = corner(i + 1, j + 1);
            const d = corner(i, j + 1);
            // (a, b, c, d) runs counter-clockwise seen from above
            soup.quad(a, b, c, d, 0, 0, undefined, [srgb(color[0]), srgb(color[1]), srgb(color[2])]);
        }
    const mesh = soup.build();
    return { vertices: mesh.vertices, indices: mesh.indices, color: mesh.color! };
}
