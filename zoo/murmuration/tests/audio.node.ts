import { expect, setDefaultTimeout, test } from "bun:test";
import { Transform } from "@dylanebert/shallot";
import { Clips, Sound } from "@dylanebert/shallot/audio";
import { pointerMove, pressKey, releaseKey } from "@dylanebert/shallot/input";
import { TIMEOUT } from "@dylanebert/shallot/testing";
import { AudioClips } from "../src/plugin/audio";
import { withExhibit } from "./exhibit";
import { need3D } from "./helpers";
import { POINTER } from "./pointer";
import { decodeAll } from "./records";

setDefaultTimeout(TIMEOUT.node);

// @spec NC-ZOO-VIEW-009
test("startup registers the procedural clips: four patches (1..4) in three pitch variants each, and no patch 5", async () => {
    await withExhibit(({ world }) => {
        const ids = world.resource(AudioClips).ids;
        expect(world.resource(Clips).length).toBeGreaterThanOrEqual(12);
        for (const patch of [1, 2, 3, 4]) expect(ids[patch], `patch ${patch}`).toHaveLength(3);
        expect(ids[5]).toBeUndefined();
        expect(ids.filter((v) => v !== undefined).length).toBe(4);
    });
});

// @spec NC-ZOO-VIEW-009
test("an event of patch 5 (the retired chime) is ignored, an event of patch 1 plays", async () => {
    await withExhibit((x) => {
        const { world, host } = x;
        const event = (patch: number) => ({
            tickId: 0n, posXMm: 1000, posYMm: -2000, posZMm: 9000, soundPatchId: patch, pitchOffsetCents: 0, gainMilliDb: 0, flags: 0, sourceEntityId: 70,
        });
        const before = new Set(world.query([Sound, Transform]));
        const fresh = () => [...world.query([Sound, Transform])].filter((e) => !before.has(e)).length;
        host.audio.push(event(5)); // the events the upload system handed over
        world.step(0);
        expect(fresh()).toBe(0);
        expect(host.audio).toEqual([]); // taken, whether it played or not
        host.audio.push(event(5), event(1));
        world.step(0);
        expect(fresh()).toBe(1);
    });
});

// @spec NC-ZOO-VIEW-009
test("the server drains the module's audio ring after the request: nothing is left in it when the frame is done", async () => {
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
        const logged = x.server.ingressLog.length;
        world.step(0);
        releaseKey(world, "KeyP");
        const spawn = decodeAll(x.server.ingressLog.bytes(), logged).find((r) => r.category === 1)!;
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
