import { describe, expect, test } from "bun:test";
import { birdMesh, bugMesh, type RawMesh } from "../src/plugin/mesh";

/** One vertex of a flat-shaded mesh: eight floats `px py pz u nx ny nz v`. */
interface Vertex {
    p: [number, number, number];
    part: number;
    weight: number;
}

function vertices(mesh: RawMesh): Vertex[] {
    const out: Vertex[] = [];
    for (let i = 0; i < mesh.vertices.length; i += 8) {
        const v = mesh.vertices;
        out.push({ p: [v[i]!, v[i + 1]!, v[i + 2]!], part: v[i + 3]!, weight: v[i + 7]! });
    }
    return out;
}

const key = (p: readonly number[]) => p.map((c) => c.toFixed(4)).join(",");
/** Distinct positions of the wing vertices (`u = 1`) on one side (`sign` of z). */
const wingPoints = (mesh: RawMesh, sign: 1 | -1) => {
    const seen = new Map<string, Vertex>();
    for (const v of vertices(mesh)) if (v.part === 1 && Math.sign(v.p[2]) === sign) seen.set(key(v.p), v);
    return [...seen.values()];
};
const triangles = (mesh: RawMesh) => mesh.indices.length / 3;

describe("birdMesh (zoo-design.md §8.2)", () => {
    // @spec NC-ZOO-VIEW-005
    test("is a small flat-shaded triangle soup: whole triangles, the body tagged 0 and the wings tagged 1, at most twenty triangles", () => {
        const mesh = birdMesh();
        expect(mesh.indices.length % 3).toBe(0);
        expect(mesh.vertices.length / 8).toBe(mesh.indices.length);
        expect(triangles(mesh)).toBeLessThanOrEqual(20);
        const parts = new Set(vertices(mesh).map((v) => v.part));
        expect([...parts].sort()).toEqual([0, 1]);
        for (const v of vertices(mesh)) expect(v.weight).toBeGreaterThanOrEqual(0);
    });

    // @spec NC-ZOO-VIEW-005
    test("each wing is rounded, not a sharp quad: at least five distinct points and three triangles per side, one apex reaching farther out than every other point, and the same wing on both sides", () => {
        const mesh = birdMesh();
        for (const sign of [1, -1] as const) {
            const points = wingPoints(mesh, sign);
            expect(points.length, `side ${sign}`).toBeGreaterThanOrEqual(5);
            const reach = points.map((v) => Math.abs(v.p[2]));
            const far = Math.max(...reach);
            expect(reach.filter((r) => Math.abs(r - far) < 1e-4).length, `side ${sign}: one apex`).toBe(1);
            const wingTriangles = vertices(mesh).filter((v) => v.part === 1 && Math.sign(v.p[2]) === sign).length / 3;
            expect(wingTriangles).toBeGreaterThanOrEqual(3);
        }
        const mirrored = (sign: 1 | -1) => wingPoints(mesh, sign).map((v) => key([v.p[0], v.p[1], Math.abs(v.p[2])])).sort();
        expect(mirrored(-1)).toEqual(mirrored(1));
    });

    // @spec NC-ZOO-VIEW-005
    test("the wing's flap weight rises from 0 at the root to 1 at the tip, so the wing flexes and the root stays on the body", () => {
        const mesh = birdMesh();
        for (const sign of [1, -1] as const) {
            const points = wingPoints(mesh, sign);
            const root = points.filter((v) => Math.abs(v.p[2]) < 0.1);
            const out = points.filter((v) => Math.abs(v.p[2]) > 0.3);
            expect(root.length).toBeGreaterThanOrEqual(2);
            for (const v of root) expect(v.weight).toBe(0);
            expect(out.length).toBeGreaterThanOrEqual(3);
            for (const v of out) expect(v.weight).toBe(1);
            const apex = points.reduce((a, b) => (Math.abs(b.p[2]) > Math.abs(a.p[2]) ? b : a));
            expect(apex.weight).toBe(1);
            for (const v of points) {
                expect(v.weight).toBeGreaterThanOrEqual(0);
                expect(v.weight).toBeLessThanOrEqual(1);
            }
        }
    });

    // @spec NC-ZOO-VIEW-005
    test("the nose points along local +x and the bird is about 0.45 m long and 0.8 m across", () => {
        const points = vertices(birdMesh()).map((v) => v.p);
        const xs = points.map((p) => p[0]);
        const zs = points.map((p) => p[2]);
        expect(Math.max(...xs)).toBeGreaterThan(Math.abs(Math.min(...xs)));
        expect(Math.max(...xs) - Math.min(...xs)).toBeGreaterThan(0.35);
        expect(Math.max(...xs) - Math.min(...xs)).toBeLessThan(0.55);
        expect(Math.max(...zs) - Math.min(...zs)).toBeGreaterThan(0.6);
        expect(Math.max(...zs) - Math.min(...zs)).toBeLessThan(1.0);
    });
});

describe("bugMesh (zoo-design.md §8.2)", () => {
    // @spec NC-ZOO-VIEW-005, NC-ZOO-VIEW-007
    test("is a small triangle soup of a short body (u = 0) and two wings (u = 1), at most forty triangles", () => {
        const mesh = bugMesh();
        expect(mesh.indices.length % 3).toBe(0);
        expect(mesh.vertices.length / 8).toBe(mesh.indices.length);
        expect(triangles(mesh)).toBeGreaterThanOrEqual(8);
        expect(triangles(mesh)).toBeLessThanOrEqual(40);
        expect([...new Set(vertices(mesh).map((v) => v.part))].sort()).toEqual([0, 1]);
    });

    // @spec NC-ZOO-VIEW-005
    test("the body is a unit-length spindle along local x (the shader scales it per species); the wings are in unit chord and half-span units, one on each side of the body", () => {
        const mesh = bugMesh();
        const all = vertices(mesh);
        const body = all.filter((v) => v.part === 0);
        const xs = body.map((v) => v.p[0]);
        expect(Math.min(...xs)).toBeCloseTo(-0.5, 6);
        expect(Math.max(...xs)).toBeCloseTo(0.5, 6);
        for (const v of body) expect(Math.hypot(v.p[1], v.p[2])).toBeLessThan(0.3);
        for (const sign of [1, -1] as const) {
            const wing = wingPoints(mesh, sign);
            expect(wing.length, `side ${sign}`).toBeGreaterThanOrEqual(4);
            const reach = Math.max(...wing.map((v) => Math.abs(v.p[2])));
            expect(reach).toBeCloseTo(1, 6);
            for (const v of wing) expect(Math.abs(v.p[0])).toBeLessThanOrEqual(0.5 + 1e-6);
        }
    });

    // @spec NC-ZOO-VIEW-005
    test("a wing's flap weight is 0 at the root and 1 at the tip; the body carries three section tags 0, 0.5 and 1 (a bee's bands)", () => {
        const mesh = bugMesh();
        for (const sign of [1, -1] as const) {
            const wing = wingPoints(mesh, sign);
            for (const v of wing) {
                expect(v.weight).toBeGreaterThanOrEqual(0);
                expect(v.weight).toBeLessThanOrEqual(1);
            }
            expect(wing.filter((v) => Math.abs(v.p[2]) < 0.1).every((v) => v.weight === 0)).toBe(true);
            expect(wing.filter((v) => Math.abs(v.p[2]) > 0.9).every((v) => v.weight === 1)).toBe(true);
        }
        const tags = [...new Set(vertices(mesh).filter((v) => v.part === 0).map((v) => v.weight))].sort();
        expect(tags).toEqual([0, 0.5, 1]);
    });
});
