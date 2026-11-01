import { expect, setDefaultTimeout, test } from "bun:test";
import { MeshInstance, Transform } from "@dylanebert/shallot";
import { MeshMaterial } from "@dylanebert/shallot/standard/rendering";
import { TIMEOUT } from "@dylanebert/shallot/testing";
import { withExhibit } from "./exhibit";
import { W } from "./records";

setDefaultTimeout(TIMEOUT.node);

// @spec NC-ZOO-VIEW-007
test("slot_count contiguous entities carry origin Transform, boid mesh, exhibit material and a world-sized cullBounds, and no entity is created or destroyed per tick", async () => {
    await withExhibit(({ world, module, ticks }) => {
        const slotCount = module().slotCount;
        const minRadius = 2 * W * 1e-6;
        const exhibit = (): number[] =>
            [...world.query([MeshInstance, MeshMaterial, Transform])]
                .filter((e) => Array.from(world.get(e, MeshInstance)!.cullBounds)[3]! >= minRadius)
                .sort((a, b) => a - b);

        const before = exhibit();
        expect(before.length).toBe(slotCount);
        expect(before[slotCount - 1]! - before[0]!).toBe(slotCount - 1); // contiguous eids
        for (const e of before) expect(Array.from(world.get(e, Transform)!.translation)).toEqual([0, 0, 0]);

        const entities = world.entities().length;
        ticks(9);
        world.step(0);
        expect(world.entities().length).toBe(entities);
        expect(exhibit()).toEqual(before);
        for (const e of before) expect(Array.from(world.get(e, Transform)!.translation)).toEqual([0, 0, 0]);
    });
});
