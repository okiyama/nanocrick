import { expect, setDefaultTimeout, test } from "bun:test";
import { Clips } from "@dylanebert/shallot/audio";
import { pressKey, releaseKey } from "@dylanebert/shallot/input";
import { TIMEOUT } from "@dylanebert/shallot/testing";
import { withExhibit } from "./exhibit";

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
