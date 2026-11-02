import { describe, expect, test } from "bun:test";
import { buildHill, GRASS_BASE_LINEAR, HILL_SEGMENTS, MEADOW_DEPTH_M, meadowMesh, placeFlowers, SUN_ELEVATION_DEG, sunToward, swayOffset } from "../src/plugin/park";

// zoo-design.md §3.1 / §3.4 values in micrometres (the page reads them from nz_consts_json).
const CONSTS = { W: 16_777_216, H_HILL: 4_194_304, R_HILL: 8_388_608 };
const R2 = CONSTS.R_HILL ** 2;
/** `ground(x, y)` of zoo-design.md §3.5, the test double of `nz_ground_z`. */
const ground = (x: number, y: number) => {
    const q = Math.floor((x * x + y * y) / 65536);
    return q >= R2 / 65536 ? 0 : CONSTS.H_HILL - Math.trunc((CONSTS.H_HILL * q) / 2 ** 30);
};
const N = HILL_SEGMENTS + 1;

describe("hill mesh", () => {
    // @spec NC-ZOO-VIEW-019
    test("a 96 x 96 grid: 97 x 97 vertex heights are nz_ground_z samples over [-W, W]², with the summit at 4.194304 m", () => {
        expect(HILL_SEGMENTS).toBe(96);
        const hill = buildHill(ground, CONSTS.W);
        expect(hill.heights.length).toBe(97 * 97);
        const cell = (2 * CONSTS.W) / HILL_SEGMENTS;
        for (let j = 0; j < N; j++)
            for (let i = 0; i < N; i++) {
                const want = ground(Math.round(-CONSTS.W + i * cell), Math.round(-CONSTS.W + j * cell)) * 1e-6;
                expect(Math.abs(hill.heights[j * N + i]! - want), `(${i}, ${j})`).toBeLessThan(1e-5);
            }
        expect(hill.heights[48 * N + 48]).toBeCloseTo(4.194304, 5);
        expect(hill.heights[0]).toBe(0);
        expect(hill.heights[N * N - 1]).toBe(0);
    });

    // @spec NC-ZOO-VIEW-019
    test("the triangles cover 96 x 96 cells and every vertex sits at a grid node at the sampled height, in render coordinates (x, z, -y)", () => {
        const hill = buildHill(ground, CONSTS.W);
        expect(hill.indices.length).toBe(96 * 96 * 2 * 3);
        expect(hill.vertices.length % 8).toBe(0);
        const vertexCount = hill.vertices.length / 8;
        for (const i of hill.indices) expect(i).toBeLessThan(vertexCount);
        const cellM = (2 * CONSTS.W * 1e-6) / HILL_SEGMENTS;
        for (let v = 0; v < vertexCount; v++) {
            const [x, y, z] = [hill.vertices[v * 8]!, hill.vertices[v * 8 + 1]!, hill.vertices[v * 8 + 2]!];
            const i = Math.round((x + CONSTS.W * 1e-6) / cellM);
            const j = Math.round((-z + CONSTS.W * 1e-6) / cellM); // render z is -y_sim
            expect(Math.abs(x - (-CONSTS.W * 1e-6 + i * cellM))).toBeLessThan(1e-4);
            expect(Math.abs(-z - (-CONSTS.W * 1e-6 + j * cellM))).toBeLessThan(1e-4);
            expect(Math.abs(y - hill.heights[j * N + i]!)).toBeLessThan(1e-5);
        }
    });
});

describe("flowers", () => {
    const COUNT = 12_000;
    const flowers = () => placeFlowers(ground, CONSTS, COUNT);

    // @spec NC-ZOO-VIEW-019
    test("12,000 flowers by a seeded hash: the same positions every run", () => {
        const a = flowers();
        expect(a.length).toBe(COUNT * 3);
        expect(a).toEqual(flowers());
        expect(placeFlowers(ground, CONSTS, 5).length).toBe(15);
    });

    // @spec NC-ZOO-VIEW-019
    test("each flower stands at the height nz_ground_z gives, inside the world, and none within 2 m of the summit", () => {
        const f = flowers();
        const summit = [0, CONSTS.H_HILL * 1e-6, 0];
        for (let n = 0; n < COUNT; n++) {
            const [x, y, z] = [f[3 * n]!, f[3 * n + 1]!, f[3 * n + 2]!];
            expect(Math.abs(x)).toBeLessThanOrEqual(CONSTS.W * 1e-6);
            expect(Math.abs(z)).toBeLessThanOrEqual(CONSTS.W * 1e-6);
            expect(Math.abs(y - ground(Math.round(x * 1e6), Math.round(-z * 1e6)) * 1e-6), `flower ${n}`).toBeLessThan(2e-5);
            expect(Math.hypot(x - summit[0]!, y - summit[1]!, z - summit[2]!), `flower ${n}`).toBeGreaterThanOrEqual(2 - 1e-4);
        }
    });

    // @spec NC-ZOO-VIEW-019
    test("denser on the hill than beyond it", () => {
        const f = flowers();
        const rHill = CONSTS.R_HILL * 1e-6;
        let onHill = 0;
        for (let n = 0; n < COUNT; n++) if (Math.hypot(f[3 * n]!, f[3 * n + 2]!) < rHill) onHill++;
        const hillArea = Math.PI * rHill ** 2;
        const worldArea = (2 * CONSTS.W * 1e-6) ** 2;
        expect(onHill / hillArea).toBeGreaterThan((COUNT - onHill) / (worldArea - hillArea));
    });
});

describe("petal sway", () => {
    // @spec NC-ZOO-VIEW-019
    test("sin(time × 1.3 + hash) × 3 cm", () => {
        expect(swayOffset(0, 0)).toBe(0);
        for (const [t, h] of [[0.5, 1], [3, 2.2], [100, 6.1], [1234.5, 0.3]] as const)
            expect(swayOffset(t, h)).toBeCloseTo(Math.sin(t * 1.3 + h) * 0.03, 12);
        let peak = 0;
        for (let t = 0; t < 20; t += 0.01) peak = Math.max(peak, Math.abs(swayOffset(t, 0.7)));
        expect(peak).toBeCloseTo(0.03, 4);
    });
});

describe("meadow", () => {
    const half = 64 * CONSTS.W * 1e-6;
    const mesh = () => meadowMesh(64 * CONSTS.W);

    // @spec NC-ZOO-VIEW-019
    test("a flat quad over [-64W, 64W]² (two triangles) 2 cm below ground level, in render coordinates (x, z, -y)", () => {
        expect(MEADOW_DEPTH_M).toBe(0.02);
        const m = mesh();
        expect(m.vertices.length / 8).toBe(4);
        expect(m.indices.length).toBe(6);
        const corners = new Set<string>();
        for (let v = 0; v < 4; v++) {
            const [x, y, z] = [m.vertices[v * 8]!, m.vertices[v * 8 + 1]!, m.vertices[v * 8 + 2]!];
            expect(y).toBeCloseTo(-0.02, 7); // float32
            expect(Math.abs(x)).toBeCloseTo(half, 5);
            expect(Math.abs(z)).toBeCloseTo(half, 5);
            corners.add(`${Math.sign(x)},${Math.sign(z)}`);
        }
        expect(corners.size).toBe(4);
        expect(half).toBeCloseTo(1073.741824, 9);
    });

    // @spec NC-ZOO-VIEW-019
    test("faces up (+y normal) with counter-clockwise winding seen from above, and every index names a vertex", () => {
        const m = mesh();
        for (let v = 0; v < 4; v++) {
            expect([m.vertices[v * 8 + 4], m.vertices[v * 8 + 5], m.vertices[v * 8 + 6]]).toEqual([0, 1, 0]);
        }
        for (const i of m.indices) expect(i).toBeLessThan(4);
        for (let t = 0; t < 2; t++) {
            const p = [0, 1, 2].map((k) => m.indices[3 * t + k]!).map((i) => [m.vertices[i * 8]!, m.vertices[i * 8 + 2]!]);
            // y-up, right-handed: counter-clockwise from above has a negative z-cross (x right, z toward the viewer)
            const area = (p[1]![0]! - p[0]![0]!) * (p[2]![1]! - p[0]![1]!) - (p[1]![1]! - p[0]![1]!) * (p[2]![0]! - p[0]![0]!);
            expect(area).toBeLessThan(0);
        }
    });

    // @spec NC-ZOO-VIEW-019
    test("is the base grass colour of the hill's gradient at every vertex", () => {
        const m = mesh();
        expect(m.color!.length).toBe(16);
        for (let v = 0; v < 4; v++)
            Array.from(m.color!.subarray(v * 4, v * 4 + 4)).forEach((c, k) => expect(c).toBeCloseTo([...GRASS_BASE_LINEAR, 1][k]!, 6)); // float32
        // the hill's own base colour at the unshaded foot (t = 0, shade 1) is the same colour
        const hill = buildHill(ground, CONSTS.W);
        const foot = hill.vertices.length / 8;
        let found = false;
        for (let v = 0; v < foot && !found; v++)
            if (hill.vertices[v * 8 + 1] === 0 && Math.abs(hill.colors[v * 4]! - GRASS_BASE_LINEAR[0]) < 0.25 * GRASS_BASE_LINEAR[0]) found = true;
        expect(found).toBe(true);
    });
});

describe("sun", () => {
    // @spec NC-ZOO-VIEW-019
    test("stands at elevation 55° over world -y (render +z), so the exhibit opens with the sun behind the camera", () => {
        expect(SUN_ELEVATION_DEG).toBe(55);
        const [x, y, z] = sunToward();
        expect(x).toBeCloseTo(0, 12);
        expect(y).toBeCloseTo(Math.sin((55 * Math.PI) / 180), 12);
        expect(z).toBeCloseTo(Math.cos((55 * Math.PI) / 180), 12);
        expect(Math.hypot(x, y, z)).toBeCloseTo(1, 12);
    });
});
