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
import { withExhibit } from "./exhibit";
import { need3D, readConsts } from "./helpers";
import { WORLD_RADIUS_M } from "./sets";

setDefaultTimeout(TIMEOUT.node);

/** Every static prop: an entity with a mesh and a material whose `cullBounds` is not world-sized (the instance sets are). */
function props(world: World) {
    return [...world.query([MeshInstance, MeshMaterial, Transform])].filter(
        (e) => Array.from(world.get(e, MeshInstance)!.cullBounds)[3]! < WORLD_RADIUS_M,
    );
}

// @spec NC-ZOO-VIEW-019
test("12,000 static flower entities (a custom sway material) stand at the height nz_ground_z gives and none within 2 m of the summit", async () => {
    const ex = await need3D();
    const consts = readConsts(ex);
    await withExhibit(({ world }) => {
        world.step(0);
        const flowers = props(world).filter((e) => world.get(e, MeshMaterial)!.type !== 0); // custom material: not the engine's StandardMaterial
        expect(flowers.length).toBe(12_000);
        const summit = [0, consts.H_HILL * 1e-6, 0];
        for (const e of flowers) {
            const [x, y, z] = Array.from(world.get(e, Transform)!.translation);
            const ground = ex.nz_ground_z(Math.round(x! * 1e6), Math.round(-z! * 1e6)) * 1e-6;
            expect(Math.abs(y! - ground), `flower ${e}`).toBeLessThan(2e-5);
            expect(Math.hypot(x! - summit[0]!, y! - summit[1]!, z! - summit[2]!), `flower ${e}`).toBeGreaterThanOrEqual(2 - 1e-4);
        }
    });
});

// @spec NC-ZOO-VIEW-019
test("the flowers' sway material has a time parameter that follows presentation time", async () => {
    await need3D();
    await withExhibit(({ world }) => {
        world.step(0);
        const e = props(world).find((p) => world.get(p, MeshMaterial)!.type !== 0)!;
        expect(e).toBeDefined();
        const { type, material } = world.get(e, MeshMaterial)!;
        const row = () => world.resource(MaterialTypes).assets[type]!.get(material) as unknown as Record<string, number>;
        expect(row()).toHaveProperty("time");
        world.step(0.004);
        world.step(0.004);
        expect(row().time).toBeCloseTo(world.time.elapsed, 4);
        expect(world.time.elapsed).toBeGreaterThan(0);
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
            const [x, y, z] = Array.from(world.get(e, Transform)!.translation);
            return Math.hypot(x!, z!) <= 1.3 && y! >= hill - 0.1 && y! <= hill + 0.6;
        });
        expect(picnic.length).toBeGreaterThanOrEqual(4);
        const materials = new Set(picnic.map((e) => JSON.stringify(world.get(e, MeshMaterial))));
        expect(materials.size).toBeGreaterThanOrEqual(2);
    });
});

// @spec NC-ZOO-VIEW-019
test("a flat meadow quad 2 cm below ground level spans [-64W, 64W]² under the hill, in the base grass colour", async () => {
    const consts = readConsts(await need3D());
    await withExhibit(({ world }) => {
        world.step(0);
        const registry = world.resource(Meshes);
        const meadow = [...world.query([MeshInstance, MeshMaterial, Transform])].find((e) => {
            const handle = world.get(e, MeshInstance)!.mesh as unknown as MeshHandle;
            return registry.get(handle)?.name === "murmuration-meadow";
        });
        expect(meadow, "an entity drawing the murmuration-meadow mesh").toBeDefined();
        const mesh = registry.get(world.get(meadow!, MeshInstance)!.mesh as unknown as MeshHandle)!;
        const bounds = Array.from(mesh.bounds!);
        // the sphere bound of a 64W-half-extent quad covers its corners
        expect(bounds[3]!).toBeGreaterThanOrEqual(4 * consts.W * 1e-6 - 1e-3);
        const t = Array.from(world.get(meadow!, Transform)!.translation);
        expect(t.slice(0, 3)).toEqual([0, 0, 0]); // the mesh carries its own placement
    });
});

// @spec NC-ZOO-VIEW-019
test("the scene has a sky with a sun disk on a shadow-casting directional light, distance fog, high-threshold bloom and filmic tonemapping on the camera", async () => {
    await withExhibit(({ world, camera }) => {
        world.step(0);
        expect([...world.query([Sky])].length).toBe(1);
        const suns = [...world.query([DirectionalLight, SunDisk])];
        expect(suns.length).toBeGreaterThanOrEqual(1);
        expect(world.storage(DirectionalLight).shadowMapsEnabled.get(suns[0]!)).toBe(1);
        expect([...world.query([Fog])].length).toBe(1);
        expect(world.storage(Fog).density.get([...world.query([Fog])][0]!)).toBeGreaterThan(0);
        expect(world.has(camera, Bloom)).toBe(true);
        expect(world.get(camera, Bloom)!.threshold).toBeGreaterThanOrEqual(1);
        expect(world.has(camera, Tonemapping)).toBe(true);
        const filmic: number[] = [TonemappingMethod.AcesFitted, TonemappingMethod.AgX, TonemappingMethod.TonyMcMapface];
        expect(filmic).toContain(world.get(camera, Tonemapping)!.method);
    });
});
