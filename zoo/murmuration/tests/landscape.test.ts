import { describe, expect, test } from "bun:test";
import {
    BASIN_DEPTH_M,
    BASIN_RADIUS_M,
    buildTerrain,
    FOREST_COUNT,
    forestTrees,
    GRASS_COUNT,
    GRASS_RADIUS_M,
    isForest,
    LAKE_CENTRE,
    LAKE_RADIUS_M,
    LAKE_Y,
    lakeMesh,
    landscape,
    MEADOW_Y,
    OUTER_FLOWER_COUNT,
    OUTER_FLOWER_RADIUS_M,
    placeGrass,
    placeOuterFlowers,
    TERRAIN_HALF_M,
    TERRAIN_SEGMENTS,
    valueNoise,
    WOOD_COUNT,
    woodTrees,
} from "../src/plugin/landscape";
import { grassMesh, treeMesh } from "../src/plugin/mesh";
import { SUMMIT_CLEARANCE_M } from "../src/plugin/park";

// zoo-design.md §3.1 / §3.4 values in micrometres (the page reads them from nz_consts_json).
const CONSTS = { W: 16_777_216, H_HILL: 4_194_304, R_HILL: 8_388_608 };
const R2 = CONSTS.R_HILL ** 2;
/** `ground(x, y)` of zoo-design.md §3.5, the test double of `nz_ground_z`. */
const ground = (x: number, y: number) => {
    const q = Math.floor((x * x + y * y) / 65536);
    return q >= R2 / 65536 ? 0 : CONSTS.H_HILL - Math.trunc((CONSTS.H_HILL * q) / 2 ** 30);
};
const W_M = CONSTS.W * 1e-6;
const SUMMIT_Y = CONSTS.H_HILL * 1e-6;

/** Points of a polar grid out to `rMax`: `[x, z, r]`. */
function polar(rMax: number, radii: number, angles: number): [number, number, number][] {
    const out: [number, number, number][] = [];
    for (let i = 0; i <= radii; i++)
        for (let k = 0; k < angles; k++) {
            const r = (rMax * i) / radii;
            const a = (2 * Math.PI * k) / angles;
            out.push([r * Math.cos(a), r * Math.sin(a), r]);
        }
    return out;
}

describe("seeded value noise", () => {
    // @spec NC-ZOO-VIEW-023
    test("is a deterministic function of position and seed, within [0, 1], continuous, and differs between seeds", () => {
        let sum = 0;
        let n = 0;
        let differs = 0;
        for (let x = -50; x < 50; x += 0.37)
            for (let z = -50; z < 50; z += 0.41) {
                const v = valueNoise(x, z, 7);
                expect(v).toBe(valueNoise(x, z, 7));
                expect(v).toBeGreaterThanOrEqual(0);
                expect(v).toBeLessThanOrEqual(1);
                expect(Math.abs(valueNoise(x + 1e-4, z, 7) - v)).toBeLessThan(1e-3); // continuous
                if (valueNoise(x, z, 8) !== v) differs++;
                sum += v;
                n++;
            }
        expect(differs).toBeGreaterThan(0.9 * n);
        expect(sum / n).toBeGreaterThan(0.4);
        expect(sum / n).toBeLessThan(0.6);
    });
});

describe("landscape(x, z)", () => {
    // @spec NC-ZOO-VIEW-023
    test("equals the meadow level −0.02 m everywhere within 60 m of the origin", () => {
        expect(MEADOW_Y).toBe(-0.02);
        expect(landscape(0, 0)).toBe(-0.02);
        let checked = 0;
        for (const [x, z] of polar(60, 120, 90)) {
            expect(landscape(x, z), `(${x}, ${z})`).toBe(-0.02);
            checked++;
        }
        // the ring at exactly 60 m and a few corners of the world box
        for (let k = 0; k < 360; k++) expect(landscape(60 * Math.cos(k * 0.0174532925), 60 * Math.sin(k * 0.0174532925))).toBe(-0.02);
        for (const [x, z] of [[16.78, 16.78], [-16.78, 16.78], [16.78, -16.78], [-16.78, -16.78], [42, 42], [-59.9, 0], [0, 59.9]] as const)
            expect(landscape(x, z)).toBe(-0.02);
        expect(checked).toBeGreaterThan(10_000);
    });

    // @spec NC-ZOO-VIEW-023
    test("stays within [−13 m, 9 m] within 240 m and rolls: the hills between 140 m and 240 m span at least 8 m", () => {
        let lo = Infinity;
        let hi = -Infinity;
        let hillsLo = Infinity;
        let hillsHi = -Infinity;
        for (const [x, z, r] of polar(240, 240, 360)) {
            const h = landscape(x, z);
            lo = Math.min(lo, h);
            hi = Math.max(hi, h);
            const lake = Math.hypot(x - LAKE_CENTRE[0], z - LAKE_CENTRE[1]);
            if (r >= 140 && lake > 100) {
                hillsLo = Math.min(hillsLo, h);
                hillsHi = Math.max(hillsHi, h);
            }
        }
        expect(lo).toBeGreaterThanOrEqual(-13);
        expect(hi).toBeLessThanOrEqual(9);
        expect(hillsHi - hillsLo).toBeGreaterThanOrEqual(8);
    });

    // @spec NC-ZOO-VIEW-023
    test("reaches at least 60 m somewhere within 600 m, in mountains that stay below about 140 m and lie beyond 240 m", () => {
        let best = -Infinity;
        let bestR = 0;
        for (const [x, z, r] of polar(600, 300, 360)) {
            const h = landscape(x, z);
            if (h > best) [best, bestR] = [h, r];
        }
        expect(best).toBeGreaterThanOrEqual(60);
        expect(bestR).toBeGreaterThan(240);
        let highest = -Infinity;
        for (let x = -TERRAIN_HALF_M; x <= TERRAIN_HALF_M; x += 6)
            for (let z = -TERRAIN_HALF_M; z <= TERRAIN_HALF_M; z += 6) highest = Math.max(highest, landscape(x, z));
        expect(highest).toBeLessThanOrEqual(150);
    });

    // @spec NC-ZOO-VIEW-023
    test("mountains stand in more than one direction around the park, with open valleys between", () => {
        const sectors = new Array<number>(8).fill(0);
        const lows = new Array<number>(8).fill(Infinity);
        for (const [x, z, r] of polar(560, 140, 360)) {
            if (r < 300) continue;
            const sector = Math.floor(((Math.atan2(z, x) + Math.PI) / (2 * Math.PI)) * 8) % 8;
            sectors[sector] = Math.max(sectors[sector]!, landscape(x, z));
            lows[sector] = Math.min(lows[sector]!, landscape(x, z));
        }
        expect(sectors.filter((h) => h >= 40).length).toBeGreaterThanOrEqual(3);
        expect(lows.filter((h) => h <= 20).length).toBeGreaterThanOrEqual(2);
    });

    // @spec NC-ZOO-VIEW-023
    test("is deterministic: repeated calls give the same height, and the height varies with the place", () => {
        const seen = new Set<number>();
        for (const [x, z] of polar(600, 40, 60)) {
            expect(landscape(x, z)).toBe(landscape(x, z));
            seen.add(landscape(x, z));
        }
        expect(seen.size).toBeGreaterThan(100);
    });
});

describe("the lake", () => {
    // @spec NC-ZOO-VIEW-023
    test("a disc of water at −1 m centred (190 m, −140 m) of radius at least 30 m", () => {
        expect(LAKE_CENTRE).toEqual([190, -140]);
        expect(LAKE_Y).toBe(-1);
        expect(LAKE_RADIUS_M).toBeGreaterThanOrEqual(30);
        const mesh = lakeMesh();
        const count = mesh.vertices.length / 8;
        let widest = 0;
        for (let v = 0; v < count; v++) {
            const [x, y, z] = [mesh.vertices[v * 8]!, mesh.vertices[v * 8 + 1]!, mesh.vertices[v * 8 + 2]!];
            expect(y).toBe(0); // the entity's translation puts the surface at −1 m
            widest = Math.max(widest, Math.hypot(x, z));
            expect([mesh.vertices[v * 8 + 4], mesh.vertices[v * 8 + 5], mesh.vertices[v * 8 + 6]]).toEqual([0, 1, 0]);
        }
        expect(widest).toBeCloseTo(LAKE_RADIUS_M, 4);
        // the triangles tile the disc, counter-clockwise seen from above (the cross product points up)
        let area = 0;
        for (let t = 0; t < mesh.indices.length; t += 3) {
            const p = [0, 1, 2].map((k) => mesh.indices[t + k]!).map((i) => [mesh.vertices[i * 8]!, mesh.vertices[i * 8 + 2]!] as const);
            const cross = (p[1]![0] - p[0]![0]) * (p[2]![1] - p[0]![1]) - (p[1]![1] - p[0]![1]) * (p[2]![0] - p[0]![0]);
            expect(cross).toBeLessThan(0); // y-up with render z toward the viewer: counter-clockwise from above has a negative z-cross
            area += Math.abs(cross) / 2;
        }
        expect(area).toBeGreaterThan(0.98 * Math.PI * LAKE_RADIUS_M ** 2);
        expect(area).toBeLessThanOrEqual(Math.PI * LAKE_RADIUS_M ** 2);
    });

    // @spec NC-ZOO-VIEW-023
    test("its surface lies below the terrain's rim: the ground at the disc's edge and just beyond it stands above −1 m, all the way round", () => {
        for (const radius of [LAKE_RADIUS_M - 0.5, LAKE_RADIUS_M, LAKE_RADIUS_M + 1, BASIN_RADIUS_M, BASIN_RADIUS_M + 4])
            for (let k = 0; k < 720; k++) {
                const a = (2 * Math.PI * k) / 720;
                const h = landscape(LAKE_CENTRE[0] + radius * Math.cos(a), LAKE_CENTRE[1] + radius * Math.sin(a));
                expect(h, `radius ${radius}, angle ${k / 2}°`).toBeGreaterThan(LAKE_Y);
            }
    });

    // @spec NC-ZOO-VIEW-023
    test("sits in a basin 4 m deep and 70 m wide whose floor lies under the water", () => {
        expect(BASIN_DEPTH_M).toBe(4);
        expect(BASIN_RADIUS_M).toBe(35);
        const floor = landscape(LAKE_CENTRE[0], LAKE_CENTRE[1]);
        expect(floor).toBeLessThan(LAKE_Y - 1); // at least a metre of water over the middle
        let rim = 0;
        for (let k = 0; k < 360; k++) {
            const a = (2 * Math.PI * k) / 360;
            rim += landscape(LAKE_CENTRE[0] + BASIN_RADIUS_M * Math.cos(a), LAKE_CENTRE[1] + BASIN_RADIUS_M * Math.sin(a)) / 360;
        }
        expect(rim - floor).toBeGreaterThan(BASIN_DEPTH_M - 0.25);
        expect(rim - floor).toBeLessThan(BASIN_DEPTH_M + 0.25);
        // the lake is under water over most of the disc: the floor stays below −1 m out to 25 m
        for (let k = 0; k < 360; k++) {
            const a = (2 * Math.PI * k) / 360;
            expect(landscape(LAKE_CENTRE[0] + 25 * Math.cos(a), LAKE_CENTRE[1] + 25 * Math.sin(a))).toBeLessThan(LAKE_Y);
        }
    });
});

describe("terrain mesh", () => {
    let built: ReturnType<typeof buildTerrain> | undefined;
    const triangles = 200 * 200 * 2;
    const vertexAt = (v: number) => [built!.vertices[v * 8]!, built!.vertices[v * 8 + 1]!, built!.vertices[v * 8 + 2]!] as const;
    const make = () => (built = buildTerrain());

    // @spec NC-ZOO-VIEW-023
    test("a 200 × 200 flat-shaded grid over [−600 m, 600 m]² (6 m cells): three unshared vertices per triangle, eight floats each", () => {
        const terrain = (built ??= make());
        expect(TERRAIN_SEGMENTS).toBe(200);
        expect(TERRAIN_HALF_M).toBe(600);
        expect(terrain.vertices.length).toBe(triangles * 3 * 8);
        expect(terrain.indices.length).toBe(triangles * 3);
        expect(terrain.colors.length).toBe(triangles * 3 * 4);
        for (let i = 0; i < terrain.indices.length; i += 997) expect(terrain.indices[i]).toBe(i);
        let min = Infinity;
        let max = -Infinity;
        for (let v = 0; v < triangles * 3; v++) {
            const [x, , z] = vertexAt(v);
            // every vertex lies on the 6 m grid
            expect(Math.abs(x / 6 - Math.round(x / 6))).toBeLessThan(1e-4);
            expect(Math.abs(z / 6 - Math.round(z / 6))).toBeLessThan(1e-4);
            min = Math.min(min, x, z);
            max = Math.max(max, x, z);
        }
        expect(min).toBeCloseTo(-600, 3);
        expect(max).toBeCloseTo(600, 3);
    });

    // @spec NC-ZOO-VIEW-023
    test("every vertex height is landscape(x, z) at its grid node", () => {
        built ??= make();
        for (let v = 0; v < triangles * 3; v++) {
            const [x, y, z] = vertexAt(v);
            expect(Math.abs(y - landscape(x, z)), `vertex ${v}`).toBeLessThan(1e-4);
        }
    });

    // @spec NC-ZOO-VIEW-023
    test("each triangle is flat-shaded: its three stored normals are the unit face normal, pointing up, counter-clockwise seen from above", () => {
        const terrain = (built ??= make());
        for (let t = 0; t < triangles; t++) {
            const [a, b, c] = [vertexAt(3 * t), vertexAt(3 * t + 1), vertexAt(3 * t + 2)];
            const u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            const w = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
            const n = [u[1]! * w[2]! - u[2]! * w[1]!, u[2]! * w[0]! - u[0]! * w[2]!, u[0]! * w[1]! - u[1]! * w[0]!];
            const len = Math.hypot(n[0]!, n[1]!, n[2]!);
            expect(n[1]!, `triangle ${t}`).toBeGreaterThan(0);
            for (let k = 0; k < 3; k++) {
                const at = (3 * t + k) * 8;
                expect(terrain.vertices[at + 4]!).toBeCloseTo(n[0]! / len, 4);
                expect(terrain.vertices[at + 5]!).toBeCloseTo(n[1]! / len, 4);
                expect(terrain.vertices[at + 6]!).toBeCloseTo(n[2]! / len, 4);
            }
        }
    });

    // @spec NC-ZOO-VIEW-023
    test("vertex colours follow height, slope and a noise mask: meadow green near, yellow-green patches, dark forest green, grey rock, snow", () => {
        const terrain = (built ??= make());
        expect(terrain.colors.every((c) => c >= 0 && c <= 1)).toBe(true);
        const colour = (t: number) => {
            const c = [0, 1, 2].map((k) => (3 * t + k) * 4);
            for (let k = 1; k < 3; k++) for (let ch = 0; ch < 4; ch++) expect(terrain.colors[c[k]! + ch]).toBe(terrain.colors[c[0]! + ch]); // one colour per facet
            return [terrain.colors[c[0]!]!, terrain.colors[c[0]! + 1]!, terrain.colors[c[0]! + 2]!, terrain.colors[c[0]! + 3]!] as const;
        };
        const luminance = (c: readonly number[]) => 0.2126 * c[0]! + 0.7152 * c[1]! + 0.0722 * c[2]!;
        const near: number[] = [];
        const snow: number[] = [];
        const rock: number[] = [];
        const forest: number[] = [];
        const patch: number[] = [];
        for (let t = 0; t < triangles; t++) {
            const [a, b, c] = [vertexAt(3 * t), vertexAt(3 * t + 1), vertexAt(3 * t + 2)];
            const lowest = Math.min(a[1], b[1], c[1]);
            const highest = Math.max(a[1], b[1], c[1]);
            const r = Math.hypot((a[0] + b[0] + c[0]) / 3, (a[2] + b[2] + c[2]) / 3);
            const lake = Math.hypot((a[0] + b[0] + c[0]) / 3 - LAKE_CENTRE[0], (a[2] + b[2] + c[2]) / 3 - LAKE_CENTRE[1]);
            if (r < 55) near.push(t);
            else if (lowest >= 105) snow.push(t);
            else if (lowest >= 55 && highest <= 90) rock.push(t);
            else if (lake > 100 && r > 120 && r < 260 && lowest >= 4 && highest <= 20 && isForest((a[0] + b[0] + c[0]) / 3, (a[2] + b[2] + c[2]) / 3)) forest.push(t);
            else if (lake > 100 && r > 100 && r < 240 && lowest >= 0 && highest <= 8 && !isForest((a[0] + b[0] + c[0]) / 3, (a[2] + b[2] + c[2]) / 3)) patch.push(t);
        }
        expect(near.length).toBeGreaterThan(500);
        expect(snow.length).toBeGreaterThan(20);
        expect(rock.length).toBeGreaterThan(50);
        expect(forest.length).toBeGreaterThan(100);
        expect(patch.length).toBeGreaterThan(100);
        // meadow green near: green dominates
        for (const t of near) {
            const c = colour(t);
            expect(c[1], `facet ${t}`).toBeGreaterThan(1.4 * c[0]);
            expect(c[1], `facet ${t}`).toBeGreaterThan(2 * c[2]);
            expect(c[3]).toBe(1);
        }
        // snow above 95 m: bright and nearly white
        for (const t of snow) {
            const c = colour(t);
            expect(luminance(c), `facet ${t}`).toBeGreaterThan(0.6);
            expect(Math.min(c[0], c[1], c[2])).toBeGreaterThan(0.55);
        }
        // grey rock between 55 m and 90 m: little saturation
        let greyRock = 0;
        for (const t of rock) {
            const c = colour(t);
            if (Math.max(c[0], c[1], c[2]) - Math.min(c[0], c[1], c[2]) < 0.1 * Math.max(c[0], c[1], c[2])) greyRock++;
        }
        expect(greyRock).toBeGreaterThan(0.9 * rock.length);
        // dark forest green on the forested slopes: green, and darker than the near meadow
        const meanLuminance = (ts: number[]) => ts.reduce((s, t) => s + luminance(colour(t)), 0) / ts.length;
        let greenForest = 0;
        for (const t of forest) {
            const c = colour(t);
            if (c[1] > c[0] && c[1] > c[2]) greenForest++;
        }
        expect(greenForest).toBeGreaterThan(0.95 * forest.length);
        expect(meanLuminance(forest)).toBeLessThan(0.7 * meanLuminance(near));
        // yellow-green patches among the meadows of the hills: some facets are markedly yellower (red nearer green) than the near meadow
        const yellowness = (c: readonly number[]) => c[0] / c[1];
        const nearYellow = Math.max(...near.map((t) => yellowness(colour(t))));
        const patchesYellow = patch.filter((t) => yellowness(colour(t)) > nearYellow + 0.15).length;
        expect(patchesYellow).toBeGreaterThan(20);
    });

    // @spec NC-ZOO-VIEW-023
    test("is deterministic: a second build is identical", () => {
        const terrain = (built ??= make());
        expect(terrain.vertices.length).toBeGreaterThan(0);
        const again = buildTerrain();
        expect(again.vertices).toEqual(terrain.vertices);
        expect(again.colors).toEqual(terrain.colors);
    });
});

describe("forest and wood props", () => {
    let forestList: ReturnType<typeof forestTrees> | undefined;
    let woodList: ReturnType<typeof woodTrees> | undefined;
    const forest = () => (forestList ??= forestTrees());
    const wood = () => (woodList ??= woodTrees());

    // @spec NC-ZOO-VIEW-023
    test("at least 1,800 forest trees at scales 1.6 … 2.6 between 40 m and 560 m where the terrain stands between 2 m and 55 m, and a noise mask marks a forest", () => {
        expect(FOREST_COUNT).toBeGreaterThanOrEqual(1800);
        expect(forest().length).toBe(FOREST_COUNT);
        const species = new Set<number>();
        for (const tree of forest()) {
            const r = Math.hypot(tree.x, tree.z);
            expect(r).toBeGreaterThanOrEqual(40);
            expect(r).toBeLessThanOrEqual(560);
            expect(tree.scale).toBeGreaterThanOrEqual(1.6);
            expect(tree.scale).toBeLessThanOrEqual(2.6);
            expect(tree.ground).toBeGreaterThan(2);
            expect(tree.ground).toBeLessThan(55);
            expect(tree.ground).toBeCloseTo(landscape(tree.x, tree.z), 9); // it stands on the terrain
            expect(isForest(tree.x, tree.z)).toBe(true);
            expect(Number.isInteger(tree.species) && tree.species >= 0 && tree.species < 4).toBe(true);
            species.add(tree.species);
        }
        expect(species.size).toBe(4);
    });

    // @spec NC-ZOO-VIEW-023
    test("the forest mask is not vacuous: it marks some of the tall-enough ground and leaves clearings in the rest", () => {
        let marked = 0;
        let clear = 0;
        for (const [x, z, r] of polar(560, 160, 240)) {
            if (r < 40) continue;
            const h = landscape(x, z);
            if (h <= 2 || h >= 55) continue;
            if (isForest(x, z)) marked++;
            else clear++;
        }
        expect(marked).toBeGreaterThan(500);
        expect(clear).toBeGreaterThan(500);
    });

    // @spec NC-ZOO-VIEW-023
    test("at least 240 more at scales 1.0 … 1.4 between 22 m and 45 m from the origin, on the meadow", () => {
        expect(WOOD_COUNT).toBeGreaterThanOrEqual(240);
        expect(wood().length).toBe(WOOD_COUNT);
        for (const tree of wood()) {
            const r = Math.hypot(tree.x, tree.z);
            expect(r).toBeGreaterThanOrEqual(22);
            expect(r).toBeLessThanOrEqual(45);
            expect(tree.scale).toBeGreaterThanOrEqual(1.0);
            expect(tree.scale).toBeLessThanOrEqual(1.4);
            expect(tree.ground).toBeCloseTo(landscape(tree.x, tree.z), 9);
            expect(tree.ground).toBe(-0.02);
        }
    });

    // @spec NC-ZOO-VIEW-023
    test("none stands within 22 m of the origin, and no two share a position", () => {
        expect(forest().length + wood().length).toBeGreaterThanOrEqual(2040);
        const seen = new Set<string>();
        for (const tree of [...forest(), ...wood()]) {
            expect(Math.hypot(tree.x, tree.z)).toBeGreaterThanOrEqual(22);
            const key = `${tree.x.toFixed(3)},${tree.z.toFixed(3)}`;
            expect(seen.has(key), key).toBe(false);
            seen.add(key);
        }
    });

    // @spec NC-ZOO-VIEW-023
    test("placement is deterministic and every tree stands on a seeded orientation in [0, 2π)", () => {
        expect(forest().length).toBeGreaterThan(0);
        expect(wood().length).toBeGreaterThan(0);
        expect(forestTrees()).toEqual(forest());
        expect(woodTrees()).toEqual(wood());
        expect(forestTrees(10)).toEqual(forest().slice(0, 10));
        for (const tree of [...forest(), ...wood()]) {
            expect(tree.turn).toBeGreaterThanOrEqual(0);
            expect(tree.turn).toBeLessThan(2 * Math.PI);
        }
    });
});

describe("grass tufts and outer flowers", () => {
    const grass = () => placeGrass(ground, CONSTS, GRASS_COUNT);

    // @spec NC-ZOO-VIEW-019
    test("24,000 grass tufts within 48 m of the origin by a seeded hash: the same positions every run", () => {
        expect(GRASS_COUNT).toBe(24_000);
        expect(GRASS_RADIUS_M).toBe(48);
        const a = grass();
        expect(a.length).toBe(GRASS_COUNT * 3);
        expect(a).toEqual(grass());
        expect(placeGrass(ground, CONSTS, 5).length).toBe(15);
        for (let n = 0; n < GRASS_COUNT; n++) expect(Math.hypot(a[3 * n]!, a[3 * n + 2]!), `tuft ${n}`).toBeLessThanOrEqual(GRASS_RADIUS_M);
    });

    // @spec NC-ZOO-VIEW-019
    test("inside the world box each tuft stands at the height nz_ground_z gives, outside it at the landscape's height, and none within the summit clearance", () => {
        expect(SUMMIT_CLEARANCE_M).toBeGreaterThanOrEqual(2);
        const a = grass();
        let inside = 0;
        let outside = 0;
        for (let n = 0; n < GRASS_COUNT; n++) {
            const [x, y, z] = [a[3 * n]!, a[3 * n + 1]!, a[3 * n + 2]!];
            const edge = Math.max(Math.abs(x), Math.abs(z)) - W_M;
            if (Math.abs(edge) < 1e-4) {
                // within a tenth of a millimetre of the box's edge the two grounds meet: either height is right
                const onHill = Math.abs(y - ground(Math.round(x * 1e6), Math.round(-z * 1e6)) * 1e-6) < 2e-5;
                expect(onHill || Math.abs(y - landscape(x, z)) < 1e-5, `tuft ${n}`).toBe(true);
            } else if (edge < 0) {
                inside++;
                expect(Math.abs(y - ground(Math.round(x * 1e6), Math.round(-z * 1e6)) * 1e-6), `tuft ${n}`).toBeLessThan(2e-5);
            } else {
                outside++;
                expect(Math.abs(y - landscape(x, z)), `tuft ${n}`).toBeLessThan(1e-5);
            }
            expect(Math.hypot(x, y - SUMMIT_Y, z), `tuft ${n}`).toBeGreaterThanOrEqual(2 - 1e-4);
        }
        expect(inside).toBeGreaterThan(0.2 * GRASS_COUNT);
        expect(outside).toBeGreaterThan(0.4 * GRASS_COUNT);
    });

    // @spec NC-ZOO-VIEW-019
    test("4,000 outer flowers stand beyond the world box within 40 m of the origin at the landscape's height", () => {
        expect(OUTER_FLOWER_COUNT).toBe(4_000);
        expect(OUTER_FLOWER_RADIUS_M).toBe(40);
        const f = placeOuterFlowers(OUTER_FLOWER_COUNT);
        expect(f.length).toBe(OUTER_FLOWER_COUNT * 3);
        expect(f).toEqual(placeOuterFlowers(OUTER_FLOWER_COUNT));
        expect(placeOuterFlowers(7).length).toBe(21);
        for (let n = 0; n < OUTER_FLOWER_COUNT; n++) {
            const [x, y, z] = [f[3 * n]!, f[3 * n + 1]!, f[3 * n + 2]!];
            expect(Math.max(Math.abs(x), Math.abs(z)), `flower ${n}`).toBeGreaterThan(W_M);
            expect(Math.hypot(x, z), `flower ${n}`).toBeLessThanOrEqual(OUTER_FLOWER_RADIUS_M);
            expect(Math.abs(y - landscape(x, z)), `flower ${n}`).toBeLessThan(1e-5);
        }
    });
});

describe("the meshes of the grass and the forest", () => {
    // @spec NC-ZOO-VIEW-019
    test("a grass tuft is three blades of one triangle each, tagged for the sway material: u = 1 on every vertex, v = 1 on the tips and 0 on the roots, a fifth of a metre tall", () => {
        const mesh = grassMesh();
        expect(mesh.indices.length).toBe(9);
        expect(mesh.vertices.length).toBe(9 * 8);
        let tips = 0;
        let roots = 0;
        let tallest = 0;
        for (let v = 0; v < 9; v++) {
            const [y, u, weight] = [mesh.vertices[v * 8 + 1]!, mesh.vertices[v * 8 + 3]!, mesh.vertices[v * 8 + 7]!];
            expect(u).toBe(1); // the tag the sway material moves
            if (weight === 1) {
                tips++;
                tallest = Math.max(tallest, y);
                expect(y).toBeGreaterThan(0.1);
            } else {
                roots++;
                expect(weight).toBe(0);
                expect(y).toBe(0);
            }
        }
        expect([tips, roots]).toEqual([3, 6]);
        expect(tallest).toBeLessThanOrEqual(0.25);
        expect(mesh.color).toBeUndefined();
    });

    // @spec NC-ZOO-VIEW-023
    test("the forest's tree mesh has the exhibit tree mesh's geometry and adds vertex colours: bark on the trunk (u = 0), the species' green on the canopy (u = 1)", () => {
        const bark = [0.2, 0.11, 0.05] as const;
        const green = [0.14, 0.58, 0.18] as const;
        const plain = treeMesh(4.194304, 2.097152);
        const coloured = treeMesh(4.194304, 2.097152, { trunk: bark, canopy: green });
        expect(plain.color).toBeUndefined();
        expect(coloured.vertices).toEqual(plain.vertices);
        expect(coloured.indices).toEqual(plain.indices);
        const count = coloured.vertices.length / 8;
        expect(coloured.color!.length).toBe(count * 4);
        let trunk = 0;
        let canopy = 0;
        for (let v = 0; v < count; v++) {
            const shade = coloured.vertices[v * 8 + 7]!;
            const c = [coloured.color![v * 4]!, coloured.color![v * 4 + 1]!, coloured.color![v * 4 + 2]!, coloured.color![v * 4 + 3]!];
            const tint = coloured.vertices[v * 8 + 3] === 0 ? bark : green;
            if (tint === bark) trunk++;
            else canopy++;
            for (let ch = 0; ch < 3; ch++) expect(c[ch]!).toBeCloseTo(Math.min(1, tint[ch]! * shade), 6); // the tint scaled by the facet shade
            expect(c[3]).toBe(1);
        }
        expect(trunk).toBeGreaterThan(0);
        expect(canopy).toBeGreaterThan(trunk);
    });
});
