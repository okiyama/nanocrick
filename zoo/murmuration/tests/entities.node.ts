import { expect, setDefaultTimeout, test } from "bun:test";
import { Transform } from "@dylanebert/shallot";
import { TIMEOUT } from "@dylanebert/shallot/testing";
import { withExhibit } from "./exhibit";
import { instanceSets } from "./sets";

setDefaultTimeout(TIMEOUT.node);

// @spec NC-ZOO-VIEW-007
test("three contiguous instance sets (slot_count birds, 64 trees, 64 markers) carry origin Transform, a mesh, a material of the set's own type and a world-sized cullBounds, and no entity is created or destroyed per tick", async () => {
    await withExhibit(({ world, module, ticks }) => {
        world.step(0); // the first frame may add the engine's own infrastructure entities (shadow cascades)
        const slotCount = module().slotCount;
        const sets = instanceSets(world);

        expect(sets.map((s) => s.eids.length).sort((a, b) => b - a)).toEqual([slotCount, 64, 64]);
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
