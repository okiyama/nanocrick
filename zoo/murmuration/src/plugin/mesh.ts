// Procedural low-poly meshes of the exhibit and the park, in shallot's mesh layout: eight floats per vertex
// (`px py pz u nx ny nz v`), flat-shaded (three unshared vertices per triangle). The otherwise unused `u` and
// `v` carry tags the vertex functions read: `u` names the part (body/wing, trunk/canopy, petal/stem) and `v` a
// per-part weight (wing-tip or petal-tip flap, facet shade).
import { type World, Meshes } from "@dylanebert/shallot";

export type V3 = readonly [number, number, number];
export type Rgb = readonly [number, number, number];

const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const scale = (a: V3, s: number): V3 => [a[0] * s, a[1] * s, a[2] * s];
const cross = (a: V3, b: V3): V3 => [
    a[1] * b[2] - a[2] * b[1],
    a[2] * b[0] - a[0] * b[2],
    a[0] * b[1] - a[1] * b[0],
];
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const normalize = (a: V3): V3 => {
    const l = Math.hypot(a[0], a[1], a[2]) || 1;
    return [a[0] / l, a[1] / l, a[2] / l];
};

export interface RawMesh {
    vertices: Float32Array;
    indices: Uint32Array;
    /** RGBA per vertex, when any triangle carried a colour. */
    color?: Float32Array;
}

/** A triangle soup with flat normals. */
export class Soup {
    private readonly v: number[] = [];
    private readonly c: number[] = [];
    private colored = false;

    /**
     * One triangle. `inside` (a point inside the solid) orients it outward; without it the winding stands.
     * `u` is the part tag; `w` the per-corner weight tags (`v`), one number for all three corners.
     */
    tri(a: V3, b: V3, c: V3, u: number, w: number | V3 = 0, inside?: V3, color?: Rgb): this {
        let [p, q, r] = [a, b, c];
        let weights: V3 = typeof w === "number" ? [w, w, w] : w;
        let n = cross(sub(q, p), sub(r, p));
        if (inside) {
            const centre = scale(add(add(p, q), r), 1 / 3);
            if (dot(n, sub(centre, inside)) < 0) {
                [q, r] = [r, q];
                weights = [weights[0], weights[2], weights[1]];
                n = cross(sub(q, p), sub(r, p));
            }
        }
        const nn = normalize(n);
        [p, q, r].forEach((pt, i) => {
            this.v.push(pt[0], pt[1], pt[2], u, nn[0], nn[1], nn[2], weights[i]!);
            this.c.push(color?.[0] ?? 1, color?.[1] ?? 1, color?.[2] ?? 1, 1);
        });
        if (color) this.colored = true;
        return this;
    }

    quad(a: V3, b: V3, c: V3, d: V3, u: number, w: number | [number, number, number, number] = 0, inside?: V3, color?: Rgb): this {
        const ws: [number, number, number, number] = typeof w === "number" ? [w, w, w, w] : w;
        return this.tri(a, b, c, u, [ws[0], ws[1], ws[2]], inside, color).tri(a, c, d, u, [ws[0], ws[2], ws[3]], inside, color);
    }

    build(): RawMesh {
        const count = this.v.length / 8;
        const indices = new Uint32Array(count);
        for (let i = 0; i < count; i++) indices[i] = i;
        return { vertices: new Float32Array(this.v), indices, ...(this.colored ? { color: new Float32Array(this.c) } : {}) };
    }
}

/** Deterministic pseudo-random sequence in `[0, 1)` (mulberry32). */
export function sequence(seed: number): () => number {
    let s = seed >>> 0;
    return () => {
        s = (s + 0x6d2b79f5) >>> 0;
        let t = s;
        t = Math.imul(t ^ (t >>> 15), t | 1);
        t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
        return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
}

/** An icosphere's unit vertices and faces (one subdivision: 80 faces). */
function icosphere(): { points: V3[]; faces: [number, number, number][] } {
    const t = (1 + Math.sqrt(5)) / 2;
    const base: V3[] = [
        [-1, t, 0], [1, t, 0], [-1, -t, 0], [1, -t, 0],
        [0, -1, t], [0, 1, t], [0, -1, -t], [0, 1, -t],
        [t, 0, -1], [t, 0, 1], [-t, 0, -1], [-t, 0, 1],
    ];
    const points = base.map(normalize);
    let faces: [number, number, number][] = [
        [0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11],
        [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8],
        [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9],
        [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1],
    ];
    const cache = new Map<string, number>();
    const midpoint = (a: number, b: number) => {
        const key = a < b ? `${a}:${b}` : `${b}:${a}`;
        let index = cache.get(key);
        if (index === undefined) {
            points.push(normalize(scale(add(points[a]!, points[b]!), 0.5)));
            index = points.length - 1;
            cache.set(key, index);
        }
        return index;
    };
    faces = faces.flatMap(([a, b, c]) => {
        const ab = midpoint(a, b);
        const bc = midpoint(b, c);
        const ca = midpoint(c, a);
        return [[a, ab, ca], [b, bc, ab], [c, ca, bc], [ab, bc, ca]] as [number, number, number][];
    });
    return { points, faces };
}

/** `tint` scaled by a facet shade, channels kept within `[0, 1]`. */
const shaded = (tint: Rgb, shade: number): Rgb => [Math.min(1, tint[0] * shade), Math.min(1, tint[1] * shade), Math.min(1, tint[2] * shade)];

/**
 * A low-poly blob: an icosphere of `radius` at `centre`, vertices pushed in and out by `jitter` (a fraction of the radius).
 * With `tint` every facet also carries that colour scaled by its shade.
 */
function blob(soup: Soup, centre: V3, radius: number, jitter: number, rand: () => number, u: number, shade: number, tint?: Rgb): void {
    const { points, faces } = icosphere();
    const moved = points.map((p) => add(centre, scale(p, radius * (1 + jitter * (rand() * 2 - 1)))));
    for (const [a, b, c] of faces) {
        const w = shade * (0.8 + 0.4 * rand());
        soup.tri(moved[a]!, moved[b]!, moved[c]!, u, w, centre, tint ? shaded(tint, w) : undefined);
    }
}

/**
 * A closed prism from `y0` to `y1` with `sides` sides, radii `r0` at the bottom and `r1` at the top, around the y axis;
 * with `tint` every side also carries that colour scaled by its shade.
 */
function prism(soup: Soup, sides: number, y0: number, y1: number, r0: number, r1: number, u: number, shade: (side: number) => number, tint?: Rgb): void {
    const ring = (y: number, r: number, i: number): V3 => {
        const a = (i / sides) * Math.PI * 2;
        return [Math.cos(a) * r, y, Math.sin(a) * r];
    };
    const inside: V3 = [0, (y0 + y1) / 2, 0];
    for (let i = 0; i < sides; i++) {
        const j = (i + 1) % sides;
        const colour = tint ? shaded(tint, shade(i)) : undefined;
        soup.quad(ring(y0, r0, i), ring(y0, r0, j), ring(y1, r1, j), ring(y1, r1, i), u, shade(i), inside, colour);
        soup.tri([0, y1, 0], ring(y1, r1, j), ring(y1, r1, i), u, shade(i), inside, colour);
        soup.tri([0, y0, 0], ring(y0, r0, i), ring(y0, r0, j), u, shade(i), inside, colour);
    }
}

/** The bird's overall size factor on the dimensions in {@link birdMesh}. */
const BIRD_SCALE = 0.85;

/**
 * One rounded paper wing on `side` (`1` or `-1`, the sign of `z`): a quad from the root to mid-span, a quad out to the
 * tips and an apex triangle that closes the outline in a curve instead of a sharp edge. `u` tags the part; the weight
 * tags `v` rise from `0` at the root through `mid` at mid-span to `1` at the tip, so the flap bends the wing.
 * `at(x, y, z)` places a point of the unit-side wing in the mesh's own units.
 */
function roundedWing(soup: Soup, side: number, u: number, mid: number, at: (x: number, y: number, z: number) => V3): void {
    const root0 = at(0.5, 0, 0.05);
    const root1 = at(-0.5, 0, 0.05);
    const midTrail = at(-0.5, 0.01, 0.52);
    const midLead = at(0.35, 0.01, 0.5);
    const tipTrail = at(-0.4, 0.02, 0.88);
    const tipLead = at(0.1, 0.02, 0.84);
    const apex = at(-0.15, 0.025, 1);
    const flip = (p: V3): V3 => [p[0], p[1], p[2] * side];
    soup.quad(flip(root0), flip(root1), flip(midTrail), flip(midLead), u, [0, 0, mid, mid]);
    soup.quad(flip(midLead), flip(midTrail), flip(tipTrail), flip(tipLead), u, [mid, mid, 1, 1]);
    soup.tri(flip(tipLead), flip(tipTrail), flip(apex), u, 1);
}

/**
 * The paper bird, about 0.45 m long and 0.8 m across: a dart body (`u = 0`) with its nose on local `+x`, up on `+y`,
 * and two swept paper wings (`u = 1`) along `±z`, each a rounded outline of seven points that ends in an apex. Wing
 * vertices carry the flap weight in `v` (`0` at the root, `0.4` at mid-span, `1` at the tip), so the wing bends from the
 * body out; body vertices carry a facet shade in `v`. The wings are single surfaces, drawn double-sided.
 * @spec NC-ZOO-VIEW-005, NC-ZOO-VIEW-007
 */
export function birdMesh(): RawMesh {
    const soup = new Soup();
    const tip: V3 = [0.3, 0, 0];
    const top: V3 = [-0.22, 0.08, 0];
    const left: V3 = [-0.22, -0.055, 0.065];
    const right: V3 = [-0.22, -0.055, -0.065];
    const inside: V3 = [-0.05, 0, 0];
    soup.tri(tip, top, left, 0, 0.9, inside);
    soup.tri(tip, left, right, 0, 0.55, inside);
    soup.tri(tip, right, top, 0, 1, inside);
    soup.tri(top, right, left, 0, 0.7, inside);
    for (const side of [1, -1]) {
        // a point of the unit wing in the bird's units: the root sits on the body (chord 0.27, from x = 0.1 back to -0.17), the apex 0.48 out
        const at = (x: number, y: number, z: number): V3 => [-0.035 + 0.27 * x, 0.01 + y, 0.03 + (0.45 * (z - 0.05)) / 0.95];
        roundedWing(soup, side, 1, 0.4, at);
    }
    const mesh = soup.build();
    for (let i = 0; i < mesh.vertices.length; i += 8) for (let k = 0; k < 3; k++) mesh.vertices[i + k]! *= BIRD_SCALE;
    return mesh;
}

/**
 * The paper bug in unit proportions, which the bug vertex function scales per species: a spindle body (`u = 0`) of length `1`
 * along local `x`, nose on `+x`, in three sections whose tags `v` are `0` (tail), `0.5` (middle) and `1` (head), the bands of a
 * bee; and two rounded wings (`u = 1`) along `±z`, in half-span units (`z` reaches `1` at the apex) and chord units (`x` within
 * `±0.5`), flat at `y = 0`, with the flap weight `v` rising from `0` at the root to `1` at the tip.
 * @spec NC-ZOO-VIEW-005, NC-ZOO-VIEW-007
 */
export function bugMesh(): RawMesh {
    const soup = new Soup();
    const inside: V3 = [0, 0, 0];
    const tail: V3 = [-0.5, 0, 0];
    const nose: V3 = [0.5, 0, 0];
    const ring = (x: number, r: number): V3[] => [
        [x, r, 0],
        [x, 0, r],
        [x, -r, 0],
        [x, 0, -r],
    ];
    const back = ring(-0.17, 0.13);
    const front = ring(0.17, 0.12);
    for (let i = 0; i < 4; i++) {
        const j = (i + 1) % 4;
        soup.tri(tail, back[i]!, back[j]!, 0, 0, inside);
        soup.quad(back[i]!, back[j]!, front[j]!, front[i]!, 0, 0.5, inside);
        soup.tri(front[i]!, front[j]!, nose, 0, 1, inside);
    }
    for (const side of [1, -1]) {
        roundedWing(soup, side, 1, 0.5, (x, y, z) => [x, y, z]);
    }
    return soup.build();
}

/** The colours (linear RGB) of a tree mesh that carries its own vertex colours: bark and one species' canopy green. */
export interface TreeColors {
    trunk: Rgb;
    canopy: Rgb;
}

/**
 * A tree centred on its canopy centre (the entity's position): a tapered trunk (`u = 0`) reaching `trunkLength`
 * metres below it, and a canopy (`u = 1`) of `canopyRadius` metres made of one main blob and three smaller ones.
 * `v` is a facet shade in about `[0.8, 1.2]`. The geometry is the same with or without `colors`; with them every
 * facet also carries its vertex colour (the forest's props, which a standard material draws).
 */
export function treeMesh(trunkLength: number, canopyRadius: number, colors?: TreeColors): RawMesh {
    const soup = new Soup();
    const rand = sequence(0x7ee5);
    prism(soup, 8, -trunkLength, -0.2 * canopyRadius, canopyRadius * 0.11, canopyRadius * 0.06, 0, (i) => 0.8 + 0.4 * ((i * 7) % 5) / 4, colors?.trunk);
    blob(soup, [0, 0, 0], canopyRadius, 0.1, rand, 1, 1, colors?.canopy);
    blob(soup, [0.55 * canopyRadius, -0.3 * canopyRadius, 0.2 * canopyRadius], 0.62 * canopyRadius, 0.12, rand, 1, 1, colors?.canopy);
    blob(soup, [-0.5 * canopyRadius, -0.38 * canopyRadius, -0.3 * canopyRadius], 0.58 * canopyRadius, 0.12, rand, 1, 1, colors?.canopy);
    blob(soup, [0.1 * canopyRadius, 0.6 * canopyRadius, -0.25 * canopyRadius], 0.55 * canopyRadius, 0.12, rand, 1, 1, colors?.canopy);
    return soup.build();
}

/**
 * A paper flower standing on the origin: a thin three-sided stem (`u = 0`) and three petals (`u = 1`) that fan
 * out from its top and tilt up. Petal tips carry `v = 1`, petal roots `v = 0`: the breeze displaces the tips.
 */
export function flowerMesh(height = 0.24): RawMesh {
    const soup = new Soup();
    prism(soup, 3, 0, height, 0.009, 0.007, 0, () => 0.9);
    for (let i = 0; i < 3; i++) {
        const a = (i / 3) * Math.PI * 2 + 0.3;
        const radial: V3 = [Math.cos(a), 0, Math.sin(a)];
        const side: V3 = [-radial[2], 0, radial[0]];
        const at = (r: number, s: number, y: number): V3 => [radial[0] * r + side[0] * s, height + y, radial[2] * r + side[2] * s];
        soup.quad(at(0, 0, 0), at(0.05, -0.04, 0.012), at(0.115, 0, 0.045), at(0.05, 0.04, 0.012), 1, [0, 0, 1, 0]);
    }
    return soup.build();
}

/**
 * A tuft of grass standing on the origin: three thin blades (`u = 1`, the tag the sway material moves) that fan out from
 * the root and lean outward. Blade tips carry `v = 1`, roots `v = 0`: the breeze displaces the tips. Single surfaces,
 * drawn double-sided.
 */
export function grassMesh(height = 0.22): RawMesh {
    const soup = new Soup();
    const heights = [1, 0.74, 0.88];
    for (let i = 0; i < 3; i++) {
        const a = (i / 3) * Math.PI * 2 + 0.6;
        const radial: V3 = [Math.cos(a), 0, Math.sin(a)];
        const side: V3 = [-radial[2], 0, radial[0]];
        const root = (s: number): V3 => [radial[0] * 0.012 + side[0] * s, 0, radial[2] * 0.012 + side[2] * s];
        const tip: V3 = [radial[0] * 0.07, height * heights[i]!, radial[2] * 0.07];
        soup.tri(root(-0.011), root(0.011), tip, 1, [0, 0, 1]);
    }
    return soup.build();
}

/** A closed cylinder standing on the origin (the picnic cups). */
export function cylinderMesh(radius: number, height: number, sides = 12): RawMesh {
    const soup = new Soup();
    prism(soup, sides, 0, height, radius, radius * 1.15, 0, () => 1);
    return soup.build();
}

/** Register a mesh and return its handle. */
export function addMesh(world: World, name: string, mesh: RawMesh) {
    return world.resource(Meshes).add({ name, vertices: mesh.vertices, indices: mesh.indices, ...(mesh.color ? { color: mesh.color } : {}) });
}
