import { expect, setDefaultTimeout, test } from "bun:test";
import {
    DirectionalLight,
    MeshInstance,
    Meshes,
    type MeshHandle,
    SunDisk,
    Tonemapping,
    TonemappingMethod,
    Transform,
    type World,
} from "@dylanebert/shallot";
import { Bloom, Fog, Sky } from "@dylanebert/shallot/extras";
import { MaterialTypes, MeshMaterial } from "@dylanebert/shallot/standard/rendering";
import { TIMEOUT } from "@dylanebert/shallot/testing";
import { landscape } from "../src/plugin/landscape";
import { withExhibit } from "./exhibit";
import { need3D, readConsts } from "./helpers";
import { WORLD_RADIUS_M } from "./sets";

setDefaultTimeout(TIMEOUT.node);

const W_M = 16.777216;
/** A tree prop's canopy centre stands this far above the foot of its trunk, per unit of scale (T_TRUNK + R_CANOPY). */
const TRUNK_M = 4.194304;

/** Every static prop: an entity with a mesh and a material whose `cullBounds` is not world-sized (the instance sets are). */
function props(world: World) {
    return [...world.query([MeshInstance, MeshMaterial, Transform])].filter(
        (e) => Array.from(world.get(e, MeshInstance)!.cullBounds)[3]! < WORLD_RADIUS_M,
    );
}

/** The static props by the name of the mesh they draw. */
function byMesh(world: World): Map<string, number[]> {
    const registry = world.resource(Meshes);
    const out = new Map<string, number[]>();
    for (const e of props(world)) {
        const name = registry.get(world.get(e, MeshInstance)!.mesh as unknown as MeshHandle)?.name ?? "";
        const list = out.get(name) ?? [];
        list.push(e);
        out.set(name, list);
    }
    return out;
}

const place = (world: World, e: number) => Array.from(world.get(e, Transform)!.translation).slice(0, 3) as [number, number, number];
const meshOf = (world: World, e: number) => world.resource(Meshes).get(world.get(e, MeshInstance)!.mesh as unknown as MeshHandle)!;
const row = (world: World, e: number) => {
    const { type, material } = world.get(e, MeshMaterial)!;
    return world.resource(MaterialTypes).assets[type]!.get(material) as unknown as Record<string, number>;
};

// @spec NC-ZOO-VIEW-019
test("16,000 static flower entities share the sway material: 12,000 stand at the height nz_ground_z gives inside the world box and none within 2 m of the summit, 4,000 beyond the box within 40 m at the landscape's height", async () => {
    const ex = await need3D();
    const consts = readConsts(ex);
    await withExhibit(({ world }) => {
        world.step(0);
        const flowers = byMesh(world).get("murmuration-flower") ?? [];
        expect(flowers.length).toBe(16_000);
        const summit = [0, consts.H_HILL * 1e-6, 0];
        let inside = 0;
        let outside = 0;
        for (const e of flowers) {
            const [x, y, z] = place(world, e);
            if (Math.max(Math.abs(x), Math.abs(z)) <= W_M + 1e-3) {
                inside++;
                const ground = ex.nz_ground_z(Math.round(x * 1e6), Math.round(-z * 1e6)) * 1e-6;
                expect(Math.abs(y - ground), `flower ${e}`).toBeLessThan(2e-5);
                expect(Math.hypot(x - summit[0]!, y - summit[1]!, z - summit[2]!), `flower ${e}`).toBeGreaterThanOrEqual(2 - 1e-4);
            } else {
                outside++;
                expect(Math.hypot(x, z), `flower ${e}`).toBeLessThanOrEqual(40);
                expect(Math.abs(y - landscape(x, z)), `flower ${e}`).toBeLessThan(2e-5);
            }
            expect(row(world, e).grass, `flower ${e}`).toBe(0); // flowers keep their own colours
        }
        expect(inside).toBe(12_000);
        expect(outside).toBe(4_000);
    });
});

// @spec NC-ZOO-VIEW-019
test("24,000 grass tufts (a three-blade mesh on the sway material's grass row) stand within 48 m of the origin, on the hill's ground inside the world box and on the landscape outside it, none within 2 m of the summit", async () => {
    const ex = await need3D();
    const consts = readConsts(ex);
    await withExhibit(({ world }) => {
        world.step(0);
        const tufts = byMesh(world).get("murmuration-grass") ?? [];
        expect(tufts.length).toBe(24_000);
        expect(meshOf(world, tufts[0]!).indexCount).toBe(9); // three blades of one triangle each
        const summit = [0, consts.H_HILL * 1e-6, 0];
        let inside = 0;
        let outside = 0;
        for (const e of tufts) {
            const [x, y, z] = place(world, e);
            expect(Math.hypot(x, z), `tuft ${e}`).toBeLessThanOrEqual(48);
            if (Math.max(Math.abs(x), Math.abs(z)) <= W_M + 1e-3) {
                inside++;
                const ground = ex.nz_ground_z(Math.round(x * 1e6), Math.round(-z * 1e6)) * 1e-6;
                expect(Math.abs(y - ground), `tuft ${e}`).toBeLessThan(2e-5);
            } else {
                outside++;
                expect(Math.abs(y - landscape(x, z)), `tuft ${e}`).toBeLessThan(2e-5);
            }
            expect(Math.hypot(x - summit[0]!, y - summit[1]!, z - summit[2]!), `tuft ${e}`).toBeGreaterThanOrEqual(2 - 1e-4);
            expect(row(world, e).grass, `tuft ${e}`).toBe(1);
        }
        expect(inside).toBeGreaterThan(0.2 * 24_000);
        expect(outside).toBeGreaterThan(0.4 * 24_000);
    });
});

// @spec NC-ZOO-VIEW-019
test("the flowers' and the grass's sway rows have a time parameter that follows presentation time", async () => {
    await need3D();
    await withExhibit(({ world }) => {
        world.step(0);
        const meshes = byMesh(world);
        for (const name of ["murmuration-flower", "murmuration-grass"]) {
            const e = meshes.get(name)![0]!;
            expect(world.get(e, MeshMaterial)!.type, name).not.toBe(0); // a custom material type, not the engine's StandardMaterial
            expect(row(world, e), name).toHaveProperty("time");
        }
        world.step(0.004);
        world.step(0.004);
        expect(world.time.elapsed).toBeGreaterThan(0);
        for (const name of ["murmuration-flower", "murmuration-grass"]) expect(row(world, meshes.get(name)![0]!).time, name).toBeCloseTo(world.time.elapsed, 4);
    });
});

// @spec NC-ZOO-VIEW-019
test("a picnic sits on the summit: a blanket, a basket and two cups of at least two materials within 1.3 m of the summit's vertical axis at hill height", async () => {
    const ex = await need3D();
    const consts = readConsts(ex);
    await withExhibit(({ world }) => {
        world.step(0);
        const hill = consts.H_HILL * 1e-6;
        const picnic = props(world).filter((e) => {
            const [x, y, z] = place(world, e);
            return Math.hypot(x, z) <= 1.3 && y >= hill - 0.1 && y <= hill + 0.6;
        });
        expect(picnic.length).toBeGreaterThanOrEqual(4);
        const materials = new Set(picnic.map((e) => JSON.stringify(world.get(e, MeshMaterial))));
        expect(materials.size).toBeGreaterThanOrEqual(2);
    });
});

// @spec NC-ZOO-VIEW-019, NC-ZOO-VIEW-023
test("no meadow quad remains: the ground beyond the hill is the terrain, a 200 × 200 grid mesh over [−600 m, 600 m]² on one static entity at the origin", async () => {
    await withExhibit(({ world }) => {
        world.step(0);
        const meshes = byMesh(world);
        expect(meshes.has("murmuration-meadow")).toBe(false);
        const terrain = meshes.get("murmuration-terrain") ?? [];
        expect(terrain.length).toBe(1);
        const mesh = meshOf(world, terrain[0]!);
        expect(mesh.indexCount).toBe(200 * 200 * 2 * 3);
        // the bounding sphere covers the corners of the 1,200 m square
        expect(mesh.bounds![3]).toBeGreaterThanOrEqual(600 * Math.SQRT2 - 1);
        expect(Math.hypot(mesh.bounds![0], mesh.bounds![2])).toBeLessThan(1);
        expect(place(world, terrain[0]!)).toEqual([0, 0, 0]); // the mesh carries its own placement
    });
});

// @spec NC-ZOO-VIEW-023
test("the lake is a smooth, low-roughness blue-grey disc of water at −1 m centred (190 m, −140 m), of radius at least 30 m", async () => {
    await withExhibit(({ world }) => {
        world.step(0);
        const lake = byMesh(world).get("murmuration-lake") ?? [];
        expect(lake.length).toBe(1);
        expect(place(world, lake[0]!)).toEqual([190, -1, -140]);
        expect(meshOf(world, lake[0]!).bounds![3]).toBeGreaterThanOrEqual(30);
        const water = row(world, lake[0]!) as unknown as { perceptualRoughness: number; metallic: number; baseColor: { x: number; y: number; z: number } };
        expect(water.perceptualRoughness).toBeLessThanOrEqual(0.15);
        expect(water.baseColor.z).toBeGreaterThan(water.baseColor.x); // blue-grey
        expect(water.baseColor.z).toBeGreaterThanOrEqual(water.baseColor.y);
    });
});

// @spec NC-ZOO-VIEW-023
test("the forest: tree props of the tree mesh stand on the terrain, at least 1,800 between 40 m and 560 m (scales 1.6 … 2.6, terrain 2 m … 55 m high) and at least 240 between 22 m and 45 m (scales 1.0 … 1.4), none within 22 m", async () => {
    await withExhibit(({ world }) => {
        world.step(0);
        const meshes = byMesh(world);
        // the 64 slot-reading trees are instances of the mesh named murmuration-tree (world-sized culling spheres: not static props)
        const reference = [...world.resource(Meshes).values()].find((m) => m.name === "murmuration-tree")!.indexCount;
        const trees: number[] = [];
        for (let species = 0; species < 4; species++) {
            const list = meshes.get(`murmuration-forest-${species}`) ?? [];
            expect(list.length, `species ${species}`).toBeGreaterThan(100);
            expect(meshOf(world, list[0]!).indexCount, `species ${species}`).toBe(reference); // the tree mesh's geometry
            trees.push(...list);
        }
        let forest = 0;
        let wood = 0;
        for (const e of trees) {
            const [x, y, z] = place(world, e);
            const scale = Array.from(world.get(e, Transform)!.scale).slice(0, 3);
            expect(scale[0], `prop ${e}`).toBe(scale[1]);
            expect(scale[1], `prop ${e}`).toBe(scale[2]);
            const s = scale[0]!;
            const ground = landscape(x, z);
            expect(y, `prop ${e}`).toBeCloseTo(ground + TRUNK_M * s, 3); // the trunk's foot stands on the terrain
            const r = Math.hypot(x, z);
            expect(r, `prop ${e}`).toBeGreaterThanOrEqual(22);
            if (s >= 1.6 - 1e-6) {
                forest++;
                expect(s).toBeLessThanOrEqual(2.6 + 1e-6);
                expect(r).toBeGreaterThanOrEqual(40);
                expect(r).toBeLessThanOrEqual(560);
                expect(ground).toBeGreaterThan(2);
                expect(ground).toBeLessThan(55);
            } else {
                wood++;
                expect(s).toBeGreaterThanOrEqual(1.0 - 1e-6);
                expect(s).toBeLessThanOrEqual(1.4 + 1e-6);
                expect(r).toBeLessThanOrEqual(45);
            }
        }
        expect(forest).toBeGreaterThanOrEqual(1800);
        expect(wood).toBeGreaterThanOrEqual(240);
    });
});

// @spec NC-ZOO-VIEW-019
test("the scene has a sky with a sun disk and a moon disk on two shadow-capable directional lights, distance fog, high-threshold bloom and filmic tonemapping on the camera", async () => {
    await withExhibit(({ world, camera }) => {
        world.step(0);
        expect([...world.query([Sky])].length).toBe(1);
        const lights = [...world.query([DirectionalLight, SunDisk])].sort((a, b) => a - b);
        expect(lights.length).toBe(2);
        const shadows = world.storage(DirectionalLight).shadowMapsEnabled;
        expect(shadows.get(lights[0]!)).toBe(1); // the sun casts at time 0
        for (const light of lights) expect(world.storage(DirectionalLight).numCascades.get(light)).toBeGreaterThanOrEqual(1);
        expect([...world.query([Fog])].length).toBe(1);
        expect(world.storage(Fog).density.get([...world.query([Fog])][0]!)).toBeGreaterThan(0);
        expect(world.has(camera, Bloom)).toBe(true);
        expect(world.get(camera, Bloom)!.threshold).toBeGreaterThanOrEqual(1);
        expect(world.has(camera, Tonemapping)).toBe(true);
        const filmic: number[] = [TonemappingMethod.AcesFitted, TonemappingMethod.AgX, TonemappingMethod.TonyMcMapface];
        expect(filmic).toContain(world.get(camera, Tonemapping)!.method);
    });
});
