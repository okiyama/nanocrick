import { expect, setDefaultTimeout, test } from "bun:test";
import { Transform } from "@dylanebert/shallot";
import { Clips, Sound } from "@dylanebert/shallot/audio";
import { pointerMove, pressKey, releaseKey } from "@dylanebert/shallot/input";
import { TIMEOUT } from "@dylanebert/shallot/testing";
import { withExhibit } from "./exhibit";
import { need3D } from "./helpers";
import { POINTER } from "./pointer";
import { decodeAll } from "./records";

setDefaultTimeout(TIMEOUT.node);

// @spec NC-ZOO-VIEW-009
test("startup registers the procedural clips: five patches in three pitch variants each", async () => {
    await withExhibit(({ world }) => {
        expect(world.resource(Clips).length).toBeGreaterThanOrEqual(15);
    });
});

// @spec NC-ZOO-VIEW-009
test("every frame drains the module's audio ring", async () => {
    await withExhibit(({ world, module, ticks }) => {
        ticks(3);
        pressKey(world, "KeyP"); // a predator spawn emits 4 ROAR at ingest
        world.step(0);
        releaseKey(world, "KeyP");
        expect(module().audioDrain(1024)).toEqual([]); // the frame's Audio system already took it
    });
});

// @spec NC-ZOO-VIEW-009
test("each drained event plays at (pos_x_mm / 1000, pos_z_mm / 1000, -pos_y_mm / 1000) metres: the altitude comes from pos_z", async () => {
    await need3D();
    await withExhibit((x) => {
        const { world, ticks } = x;
        ticks(3);
        const before = new Set(world.query([Sound, Transform]));
        pointerMove(world, POINTER.x, POINTER.y);
        pressKey(world, "KeyP"); // a predator spawn emits a ROAR at its position when ingested
        const logged = x.host.ingressLog.length;
        world.step(0);
        releaseKey(world, "KeyP");
        const spawn = decodeAll(x.host.ingressLog.bytes(), logged).find((r) => r.category === 1)!;
        expect(spawn).toBeDefined();
        expect(spawn.posZ).toBeGreaterThan(1_000_000); // an air point is above the 1 m floor over the hill
        const played = [...world.query([Sound, Transform])]
            .filter((e) => !before.has(e))
            .map((e) => Array.from(world.get(e, Transform)!.translation));
        expect(played.length).toBeGreaterThan(0);
        const want = [spawn.posX / 1000 / 1000, spawn.posZ / 1000 / 1000, -spawn.posY / 1000 / 1000];
        // the event carries millimetres: positions agree to a millimetre
        expect(played.some((p) => p.every((v, i) => Math.abs(v - want[i]!) < 2e-3))).toBe(true);
    });
});
