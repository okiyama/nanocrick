import { expect, setDefaultTimeout, test } from "bun:test";
import { Transform } from "@dylanebert/shallot";
import { TIMEOUT } from "@dylanebert/shallot/testing";
import { PureModule } from "../src/sim/module";
import { withExhibit } from "./exhibit";
import { instanceSets } from "./sets";

setDefaultTimeout(TIMEOUT.node);

// @spec NC-ZOO-VIEW-007
test("three contiguous instance sets (slot_count birds, slot_count bugs, 64 trees) carry origin Transform, a mesh, a material of the set's own type and a world-sized cullBounds, and no entity is created or destroyed per tick", async () => {
    await withExhibit(({ world, module, ticks }) => {
        world.step(0); // the first frame may add the engine's own infrastructure entities (shadow cascades)
        const slotCount = module().slotCount;
        const sets = instanceSets(world);

        expect(sets.map((s) => s.eids.length).sort((a, b) => b - a)).toEqual([slotCount, slotCount, 64]);
        expect(new Set(sets.map((s) => s.type)).size).toBe(3); // one material type per set
        for (const set of sets) {
            expect(set.type).toBeGreaterThan(0); // not the engine's StandardMaterial
            expect(set.eids[set.eids.length - 1]! - set.eids[0]!).toBe(set.eids.length - 1); // contiguous eids
            for (const e of set.eids) expect(Array.from(world.get(e, Transform)!.translation)).toEqual([0, 0, 0]);
        }

        const entities = world.entities().length;
        ticks(9);
        world.step(0);
        expect(world.entities().length).toBe(entities);
        expect(instanceSets(world).map((s) => s.eids)).toEqual(sets.map((s) => s.eids));
        for (const set of sets)
            for (const e of set.eids) expect(Array.from(world.get(e, Transform)!.translation)).toEqual([0, 0, 0]);
    });
});

// @spec NC-ZOO-VIEW-007
test("each set's material parameters name its first entity (slot s is eid - first_eid)", async () => {
    await withExhibit(({ world }) => {
        world.step(0);
        const sets = instanceSets(world);
        expect(sets.length).toBe(3);
        for (const set of sets) {
            const params = set.params();
            expect(params, `set of ${set.eids.length}`).toBeDefined();
            expect(params!.firstEid).toBe(set.eids[0]!);
        }
    });
});

// @spec NC-ZOO-VIEW-014
test("with no genesis handed over the exhibit generates its own for the default load with the page module: 4,096 boids, 512 bugs, the harrier and 28 trees in 8,192 slots", async () => {
    await withExhibit(async ({ module, server }) => {
        const m = module();
        expect(m.slotCount).toBe(8192);
        expect([m.alive(0), m.alive(1), m.alive(2), m.alive(3)]).toEqual([4096, 1, 512, 28]);
        const page = await PureModule.load();
        expect(server.ingressLog.bytes()).toEqual(new Uint8Array(page.gen(7n, 8192, 4096, 512, 0n, 0n, true)));
    });
});

// @spec NC-ZOO-VIEW-014
test("the configured boids, bugs and slots decide the generated genesis; the loads are fitted into the slots, bugs first", async () => {
    await withExhibit(
        async ({ module, server }) => {
            const m = module();
            expect(m.slotCount).toBe(256);
            expect([m.alive(0), m.alive(1), m.alive(2), m.alive(3)]).toEqual([100, 1, 20, 28]);
            const page = await PureModule.load();
            expect(server.ingressLog.bytes()).toEqual(new Uint8Array(page.gen(7n, 256, 100, 20, 0n, 0n, true)));
        },
        { slotCount: 256, boids: 100, bugs: 20 },
    );
    // 4,096 boids and 512 bugs do not fit 128 slots: the 512 bugs go first, then the boids are cut to the 63 slots that remain
    await withExhibit(
        ({ module }) => {
            const m = module();
            expect(m.slotCount).toBe(128);
            expect([m.alive(0), m.alive(1), m.alive(2), m.alive(3)]).toEqual([63, 1, 0, 28]);
        },
        { slotCount: 128 },
    );
});
