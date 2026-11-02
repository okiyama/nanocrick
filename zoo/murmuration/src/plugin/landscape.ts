// The landscape around the park (zoo-design.md §8.9): presentation-only terrain, lake, forest and meadow dressing in
// render coordinates (metres, `y` up). Nothing here is state; every placement is deterministic.
// @spec NC-ZOO-VIEW-023, NC-ZOO-VIEW-019
import { CONSTS } from "../sim/consts";
import { sequence, type Rgb, type V3 } from "./mesh";
import { GRASS_BASE, srgb, SUMMIT_CLEARANCE_M } from "./park";

const UM = 1e-6;
/** The world box's half-extent in metres. */
const W_M = CONSTS.W * UM;
/** Outer flowers and grass keep this far (metres) beyond the world box's edge: no float32 rounding can put one inside. */
const BOX_MARGIN_M = 0.002;

/** The meadow level within {@link FLAT_RADIUS_M}: below the hill mesh's foot and the world box. */
export const MEADOW_Y = -0.02;
/** Within this radius (metres) the landscape is the flat meadow. */
export const FLAT_RADIUS_M = 60;
/** The meadow has become rolling hills by this radius. */
export const HILLS_FULL_M = 140;
/** Rolling hills reach this far above and below the meadow (metres). */
export const HILL_AMPLITUDE_M = 9;
/** The first octave of the hills' noise has this wavelength (metres). */
export const HILL_WAVELENGTH_M = 90;
/** Mountains begin to rise beyond this radius, up to {@link MOUNTAIN_HEIGHT_M}. */
export const MOUNTAIN_START_M = 240;
/** The mountains' own height; with the hills under them the highest crest stands a little over 140 m. */
export const MOUNTAIN_HEIGHT_M = 132;

/** The terrain grid: {@link TERRAIN_SEGMENTS} cells per side over `[−TERRAIN_HALF_M, TERRAIN_HALF_M]²`. */
export const TERRAIN_SEGMENTS = 200;
export const TERRAIN_HALF_M = 600;

/** The lake's centre `(x, z)`, the water's height, and the radius of its disc (metres). */
export const LAKE_CENTRE: readonly [number, number] = [190, -140];
export const LAKE_Y = -1;
export const LAKE_RADIUS_M = 34;
/** The basin the lake sits in: `70 m` wide and `4 m` deep. */
export const BASIN_RADIUS_M = 35;
export const BASIN_DEPTH_M = 4;
/** The basin's floor is flat out to this radius and climbs to the rim over the rest. */
const FLOOR_RADIUS_M = 24;
/** The ground around the basin is a shelf at this height, blending into the hills between 35 m and 90 m from the lake. */
const SHELF_LEVEL_M = 1;
const SHELF_OUTER_M = 90;

export const FOREST_COUNT = 1800;
export const WOOD_COUNT = 240;
export const GRASS_COUNT = 24_000;
export const GRASS_RADIUS_M = 48;
export const OUTER_FLOWER_COUNT = 4000;
export const OUTER_FLOWER_RADIUS_M = 40;

const SEED = 0x5ca1e;

const clamp01 = (v: number) => Math.max(0, Math.min(1, v));
function smoothstep(edge0: number, edge1: number, x: number): number {
    const t = clamp01((x - edge0) / (edge1 - edge0));
    return t * t * (3 - 2 * t);
}

/** A pseudo-random value in `[0, 1)` for an integer lattice point and a seed (an integer hash). */
function lattice(ix: number, iz: number, seed: number): number {
    let h = Math.imul(ix, 0x27d4eb2d) ^ Math.imul(iz, 0x165667b1) ^ Math.imul(seed, 0x9e3779b1);
    h = Math.imul(h ^ (h >>> 15), 0x85ebca6b);
    h = Math.imul(h ^ (h >>> 13), 0xc2b2ae35);
    return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
}

/** Seeded value noise in `[0, 1]`: lattice values blended by a quintic curve, continuous with continuous slope. */
export function valueNoise(x: number, z: number, seed = 0): number {
    const ix = Math.floor(x);
    const iz = Math.floor(z);
    const fx = x - ix;
    const fz = z - iz;
    const u = fx * fx * fx * (fx * (fx * 6 - 15) + 10);
    const v = fz * fz * fz * (fz * (fz * 6 - 15) + 10);
    const a = lattice(ix, iz, seed);
    const b = lattice(ix + 1, iz, seed);
    const c = lattice(ix, iz + 1, seed);
    const d = lattice(ix + 1, iz + 1, seed);
    return a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v;
}

/** Rolling hills: three octaves of noise from a 90 m wavelength, stretched toward the extremes, in `[−1, 1]`. */
function hills(x: number, z: number): number {
    let sum = 0;
    let norm = 0;
    let amplitude = 1;
    for (let octave = 0; octave < 3; octave++) {
        const wavelength = HILL_WAVELENGTH_M / 2 ** octave;
        sum += amplitude * (2 * valueNoise(x / wavelength, z / wavelength, SEED + octave) - 1);
        norm += amplitude;
        amplitude *= 0.5;
    }
    return Math.max(-1, Math.min(1, Math.tanh((1.7 * sum) / norm) / Math.tanh(1.7)));
}

/** Mountains in `[0, MOUNTAIN_HEIGHT_M]`: massifs where a thresholded low-frequency octave is high, under ridged detail, rising beyond 240 m and falling away toward the grid's edge. */
function mountains(x: number, z: number, r: number): number {
    const envelope = smoothstep(MOUNTAIN_START_M, 360, r) * (1 - smoothstep(520, 600, r));
    if (envelope <= 0) return 0;
    const massif = 0.65 * valueNoise(x / 230, z / 230, SEED + 10) + 0.35 * valueNoise(x / 115, z / 115, SEED + 12);
    const body = smoothstep(0.44, 0.68, massif);
    if (body <= 0) return 0;
    const ridge = 1 - Math.abs(2 * valueNoise(x / 80, z / 80, SEED + 11) - 1);
    const crest = 1 - Math.abs(2 * valueNoise(x / 36, z / 36, SEED + 13) - 1);
    return MOUNTAIN_HEIGHT_M * envelope * body * (0.5 + 0.35 * ridge + 0.15 * crest);
}

/**
 * The terrain's height in metres at the horizontal render position `(x, z)`: the meadow level `−0.02 m` within 60 m of the
 * origin; from 60 m to 140 m a ramp into rolling hills of up to `±9 m`; beyond 240 m a ramp into mountains of up to
 * `140 m`; and, at {@link LAKE_CENTRE}, a basin `4 m` deep and `70 m` wide in a level shelf, which holds the lake.
 * @spec NC-ZOO-VIEW-023
 */
export function landscape(x: number, z: number): number {
    const r = Math.hypot(x, z);
    if (r <= FLAT_RADIUS_M) return MEADOW_Y;
    const rolling = smoothstep(FLAT_RADIUS_M, HILLS_FULL_M, r);
    let h = MEADOW_Y + rolling * (HILL_AMPLITUDE_M * hills(x, z) - MEADOW_Y);
    h += mountains(x, z, r);
    const d = Math.hypot(x - LAKE_CENTRE[0], z - LAKE_CENTRE[1]);
    if (d < SHELF_OUTER_M) {
        h += (1 - smoothstep(BASIN_RADIUS_M, SHELF_OUTER_M, d)) * (SHELF_LEVEL_M - h);
        h -= BASIN_DEPTH_M * (1 - smoothstep(FLOOR_RADIUS_M, BASIN_RADIUS_M, d));
    }
    return h;
}

/** A noise mask that marks where forest stands: about half the ground, in groves of tens of metres. */
function forestMask(x: number, z: number): number {
    return 0.6 * valueNoise(x / 90, z / 90, SEED + 20) + 0.4 * valueNoise(x / 28, z / 28, SEED + 21);
}

/** Whether the forest's noise mask marks `(x, z)` as forest. */
export function isForest(x: number, z: number): boolean {
    return forestMask(x, z) > 0.5;
}

const SNOW: Rgb = [0.95, 0.96, 0.98];
const ROCK: Rgb = [0.45, 0.45, 0.46];
const FOREST_GREEN: Rgb = [0.06, 0.26, 0.1];
const PATCH: Rgb = [0.55, 0.62, 0.2];
const SAND: Rgb = [0.66, 0.58, 0.4];
const mix3 = (a: Rgb, b: Rgb, t: number): Rgb => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];

/**
 * The colour (linear RGB) of one facet: the hill's meadow green near the park; yellow-green patches and dark forest green
 * under the forest mask on the hills; grey rock above 45 m or on steep faces; snow above 95 m; sand at the water's edge.
 * `tan` is the slope of the facet (rise over run), `speckle` its random shade.
 */
function terrainColour(x: number, z: number, h: number, tan: number, speckle: number): Rgb {
    const r = Math.hypot(x, z);
    const far = smoothstep(45, 100, r);
    let c: Rgb = [GRASS_BASE[0] * speckle, GRASS_BASE[1] * speckle, GRASS_BASE[2] * speckle];
    c = mix3(c, PATCH, far * smoothstep(0.58, 0.72, valueNoise(x / 24, z / 24, SEED + 30)));
    const lake = Math.hypot(x - LAKE_CENTRE[0], z - LAKE_CENTRE[1]);
    c = mix3(c, SAND, (1 - smoothstep(-0.6, 0.6, h)) * (1 - smoothstep(30, 60, lake)));
    const forest = far * smoothstep(0.46, 0.54, forestMask(x, z)) * smoothstep(0.5, 3, h) * (1 - smoothstep(38, 50, h));
    c = mix3(c, [FOREST_GREEN[0] * speckle, FOREST_GREEN[1] * speckle, FOREST_GREEN[2] * speckle], forest);
    const rock = Math.max(smoothstep(38, 50, h), smoothstep(0.75, 1.1, tan));
    const shade = (0.85 + 0.3 * valueNoise(x / 12, z / 12, SEED + 31)) * (0.9 + 0.1 * speckle);
    c = mix3(c, [ROCK[0] * shade, ROCK[1] * shade, ROCK[2] * shade], rock);
    c = mix3(c, SNOW, smoothstep(90, 100, h));
    return [srgb(Math.min(1, c[0])), srgb(Math.min(1, c[1])), srgb(Math.min(1, c[2]))];
}

/** The terrain as one flat-shaded mesh in shallot's layout (`px py pz u nx ny nz v`), with a colour per facet. */
export interface TerrainMesh {
    vertices: Float32Array;
    indices: Uint32Array;
    /** RGBA per vertex (linear RGB), equal over a facet */
    colors: Float32Array;
}

/**
 * The terrain mesh: a `200 × 200` grid of `6 m` cells over `[−600 m, 600 m]²` whose node heights are
 * {@link landscape}; every cell is two triangles (the diagonal alternates), three unshared vertices each.
 * @spec NC-ZOO-VIEW-023
 */
export function buildTerrain(): TerrainMesh {
    const n = TERRAIN_SEGMENTS;
    const cell = (2 * TERRAIN_HALF_M) / n;
    const nodes = n + 1;
    const heights = new Float64Array(nodes * nodes);
    for (let j = 0; j < nodes; j++)
        for (let i = 0; i < nodes; i++) heights[j * nodes + i] = landscape(-TERRAIN_HALF_M + i * cell, -TERRAIN_HALF_M + j * cell);
    const triangles = n * n * 2;
    const vertices = new Float32Array(triangles * 3 * 8);
    const colors = new Float32Array(triangles * 3 * 4);
    const indices = new Uint32Array(triangles * 3);
    for (let k = 0; k < indices.length; k++) indices[k] = k;
    const rand = sequence(0x7e44a1);
    const point = (i: number, j: number): V3 => [-TERRAIN_HALF_M + i * cell, heights[j * nodes + i]!, -TERRAIN_HALF_M + j * cell];
    let at = 0;
    const face = (a: V3, b: V3, c: V3, speckle: number) => {
        let [p, q, s] = [a, b, c];
        let nx = (q[1] - p[1]) * (s[2] - p[2]) - (q[2] - p[2]) * (s[1] - p[1]);
        let ny = (q[2] - p[2]) * (s[0] - p[0]) - (q[0] - p[0]) * (s[2] - p[2]);
        let nz = (q[0] - p[0]) * (s[1] - p[1]) - (q[1] - p[1]) * (s[0] - p[0]);
        if (ny < 0) {
            [q, s] = [s, q]; // counter-clockwise seen from above
            nx = -nx;
            ny = -ny;
            nz = -nz;
        }
        const length = Math.hypot(nx, ny, nz) || 1;
        const tan = Math.hypot(nx, nz) / Math.max(ny, 1e-9);
        const h = (p[1] + q[1] + s[1]) / 3;
        const colour = terrainColour((p[0] + q[0] + s[0]) / 3, (p[2] + q[2] + s[2]) / 3, h, tan, speckle);
        for (const v of [p, q, s]) {
            vertices.set([v[0], v[1], v[2], 0, nx / length, ny / length, nz / length, 0], at * 8);
            colors.set([colour[0], colour[1], colour[2], 1], at * 4);
            at++;
        }
    };
    for (let j = 0; j < n; j++)
        for (let i = 0; i < n; i++) {
            const [a, b, c, d] = [point(i, j), point(i + 1, j), point(i, j + 1), point(i + 1, j + 1)];
            const speckle = () => {
                const r = rand();
                return r < 0.12 ? 0.82 : r > 0.9 ? 1.16 : 0.94 + 0.12 * rand();
            };
            // the diagonal alternates so the facets show no grain
            if ((i + j) % 2 === 0) {
                face(a, b, d, speckle());
                face(a, d, c, speckle());
            } else {
                face(a, b, c, speckle());
                face(b, d, c, speckle());
            }
        }
    return { vertices, indices, colors };
}

/**
 * The lake's disc: a fan of {@link LAKE_RADIUS_M} around the local origin at height `0` (the entity stands it at
 * {@link LAKE_Y} over {@link LAKE_CENTRE}), facing up. Its rim hides below the terrain's bank.
 * @spec NC-ZOO-VIEW-023
 */
export function lakeMesh(segments = 72): { vertices: Float32Array; indices: Uint32Array } {
    const vertices = new Float32Array((segments + 1) * 8);
    vertices.set([0, 0, 0, 0, 0, 1, 0, 0], 0);
    for (let k = 0; k < segments; k++) {
        const a = (2 * Math.PI * k) / segments;
        vertices.set([LAKE_RADIUS_M * Math.cos(a), 0, LAKE_RADIUS_M * Math.sin(a), 0, 0, 1, 0, 0], (k + 1) * 8);
    }
    const indices = new Uint32Array(segments * 3);
    for (let k = 0; k < segments; k++) indices.set([0, ((k + 1) % segments) + 1, k + 1], k * 3); // counter-clockwise seen from above
    return { vertices, indices };
}

/** A tree prop of the forest or the wood: where its trunk stands on the terrain, how large, which way it faces, which species. */
export interface TreeProp {
    x: number;
    z: number;
    /** the terrain's height at `(x, z)`: the foot of the trunk */
    ground: number;
    /** uniform scale of the tree mesh */
    scale: number;
    /** yaw, radians in `[0, 2π)` */
    turn: number;
    /** `0 … 3`: one of the four tree meshes' greens */
    species: number;
}

/** No two props of one set stand closer than this (metres): the canopies may touch but the trunks never meet. */
const SPACING_M = 2.4;

/** Candidate positions uniform over the annulus `[inner, outer]`, kept by `accept`, spaced by {@link SPACING_M}, scaled in `[lo, hi]`. */
function scatter(
    count: number,
    seed: number,
    inner: number,
    outer: number,
    scales: readonly [number, number],
    accept: (x: number, z: number, ground: number) => boolean,
): TreeProp[] {
    const rand = sequence(seed);
    const out: TreeProp[] = [];
    // spacing grid: cells of SPACING_M, so a neighbour lies in the 3 × 3 cells around a candidate
    const cells = new Map<string, TreeProp[]>();
    const key = (i: number, j: number) => `${i},${j}`;
    for (let attempt = 0; out.length < count && attempt < 400 * count; attempt++) {
        const r = Math.sqrt(inner * inner + rand() * (outer * outer - inner * inner));
        const a = rand() * 2 * Math.PI;
        const x = r * Math.cos(a);
        const z = r * Math.sin(a);
        const ground = landscape(x, z);
        if (!accept(x, z, ground)) continue;
        const [ci, cj] = [Math.floor(x / SPACING_M), Math.floor(z / SPACING_M)];
        let crowded = false;
        for (let di = -1; di <= 1 && !crowded; di++)
            for (let dj = -1; dj <= 1 && !crowded; dj++)
                for (const other of cells.get(key(ci + di, cj + dj)) ?? []) if (Math.hypot(other.x - x, other.z - z) < SPACING_M) crowded = true;
        if (crowded) continue;
        const prop: TreeProp = {
            x,
            z,
            ground,
            scale: scales[0] + rand() * (scales[1] - scales[0]),
            turn: rand() * 2 * Math.PI,
            species: Math.min(3, Math.floor(rand() * 4)),
        };
        out.push(prop);
        const k = key(ci, cj);
        const list = cells.get(k);
        if (list) list.push(prop);
        else cells.set(k, [prop]);
    }
    return out;
}

/**
 * The forest: `1,800` tree props at scales `1.6 … 2.6` between `40 m` and `560 m` from the origin where the terrain
 * stands between `2 m` and `55 m` high and the noise mask marks a forest. A prefix of a longer list for the same seed.
 * @spec NC-ZOO-VIEW-023
 */
export function forestTrees(count = FOREST_COUNT): TreeProp[] {
    return scatter(count, 0xf0e57, 40, 560, [1.6, 2.6], (x, z, ground) => ground > 2 && ground < 55 && isForest(x, z));
}

/**
 * The wood: `240` more props at scales `1.0 … 1.4` between `22 m` and `45 m` from the origin, so the park's own trees
 * continue into a wood rather than ending at the world box.
 * @spec NC-ZOO-VIEW-023
 */
export function woodTrees(count = WOOD_COUNT): TreeProp[] {
    return scatter(count, 0x600d5, 22, 45, [1.0, 1.4], () => true);
}

type GroundZ = (xUm: number, yUm: number) => number;

/** The share of the grass tufts that stand inside the world box, on the hill's ground; the rest stand on the meadow around it. */
const GRASS_INSIDE_SHARE = 0.4;
/** Of the tufts inside the box, the share drawn from the hill's disc (denser there). */
const GRASS_HILL_SHARE = 0.6;
const HILL_REACH = 1.15;

/**
 * `count` grass tuft positions in render coordinates (metres), flat `x, y, z` triples, within `48 m` of the origin by a
 * seeded hash: inside the world box at the height `groundZ` gives (denser on the hill), outside it at the landscape's
 * height, never within the summit clearance of the park's flowers.
 * @spec NC-ZOO-VIEW-019
 */
export function placeGrass(groundZ: GroundZ, consts: { W: number; H_HILL: number; R_HILL: number }, count: number): Float32Array {
    const out = new Float32Array(count * 3);
    const rand = sequence(0x9a5517);
    const half = consts.W * UM;
    const summit = consts.H_HILL * UM;
    for (let n = 0; n < count; ) {
        let x: number;
        let y: number;
        let z: number;
        if (rand() < GRASS_INSIDE_SHARE) {
            let xs: number;
            let ys: number;
            if (rand() < GRASS_HILL_SHARE) {
                const r = Math.sqrt(rand()) * consts.R_HILL * HILL_REACH;
                const a = rand() * Math.PI * 2;
                xs = Math.round(Math.cos(a) * r);
                ys = Math.round(Math.sin(a) * r);
            } else {
                xs = Math.round((rand() * 2 - 1) * consts.W);
                ys = Math.round((rand() * 2 - 1) * consts.W);
            }
            if (Math.abs(xs) > consts.W || Math.abs(ys) > consts.W) continue;
            x = xs * UM;
            y = groundZ(xs, ys) * UM;
            z = -ys * UM;
        } else {
            const r = Math.sqrt(rand()) * GRASS_RADIUS_M;
            const a = rand() * Math.PI * 2;
            x = r * Math.cos(a);
            z = r * Math.sin(a);
            if (Math.max(Math.abs(x), Math.abs(z)) <= half + BOX_MARGIN_M) continue;
            y = landscape(x, z);
        }
        if (Math.hypot(x, y - summit, z) < SUMMIT_CLEARANCE_M) continue;
        out[3 * n] = x;
        out[3 * n + 1] = y;
        out[3 * n + 2] = z;
        n++;
    }
    return out;
}

/**
 * `count` flower positions in render coordinates (metres), flat `x, y, z` triples, beyond the world box and within `40 m`
 * of the origin, at the landscape's height, by a seeded hash.
 * @spec NC-ZOO-VIEW-019
 */
export function placeOuterFlowers(count: number): Float32Array {
    const out = new Float32Array(count * 3);
    const rand = sequence(0x0f10e7);
    for (let n = 0; n < count; ) {
        const r = Math.sqrt(rand()) * OUTER_FLOWER_RADIUS_M;
        const a = rand() * Math.PI * 2;
        const x = r * Math.cos(a);
        const z = r * Math.sin(a);
        if (Math.max(Math.abs(x), Math.abs(z)) <= W_M + BOX_MARGIN_M) continue;
        out[3 * n] = x;
        out[3 * n + 1] = landscape(x, z);
        out[3 * n + 2] = z;
        n++;
    }
    return out;
}
