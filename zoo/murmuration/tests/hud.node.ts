import { expect, setDefaultTimeout, test } from "bun:test";
import { pressKey, releaseKey } from "@dylanebert/shallot/input";
import { TIMEOUT } from "@dylanebert/shallot/testing";
import { hudState } from "../src/plugin/hud";
import { withExhibit } from "./exhibit";

setDefaultTimeout(TIMEOUT.node);

const hex = (b: Uint8Array) => Buffer.from(b).toString("hex");

// @spec NC-ZOO-VIEW-010
test("the HUD state mirrors the module: tick, epoch, alive counts, state_root, DLQ, window, audio drops, frame time", async () => {
    await withExhibit(({ world, module, ticks }) => {
        const base = module().currentTick(); // the batched genesis ends with TICK 23 (NC-ZOO-VIEW-014, NC-ZOO-CONF-001)
        ticks(9);
        world.step(0);
        const m = module();
        const h = hudState(world);
        expect(h.tick).toBe(base + 3n);
        expect(h.epoch).toBe(0n);
        expect(h.alive).toEqual([m.alive(0), m.alive(1), m.alive(2)]);
        expect(h.alive[0]).toBeGreaterThan(0);
        expect(h.stateRoot).toMatch(/^[0-9a-f]{64}$/);
        expect(h.stateRoot).toBe(hex(m.stateRoot()));
        expect(h.dlqCount).toBe(m.dlqCount());
        expect([h.windowLow, h.windowHigh]).toEqual([m.windowLow(), m.currentTick()]);
        expect(h.audioDropped).toBe(m.audioDropped());
        expect(Number.isFinite(h.frameMs)).toBe(true);
    });
});

// @spec NC-ZOO-VIEW-010
test("the state_root is recomputed after every sim tick", async () => {
    await withExhibit(({ world, module, ticks }) => {
        ticks(3);
        const a = hudState(world).stateRoot;
        ticks(3);
        const b = hudState(world).stateRoot;
        expect(a).not.toBe(b);
        expect(b).toBe(hex(module().stateRoot()));
    });
});

// @spec NC-ZOO-VIEW-010
test("the HUD shows the epoch after a barrier and the last DLQ reason name after a poison record", async () => {
    await withExhibit(({ world, ticks }) => {
        ticks(123);
        world.step(0);
        expect(hudState(world).epoch).toBe(1n);
        const dlq = hudState(world).dlqCount;
        pressKey(world, "KeyV");
        world.step(0);
        releaseKey(world, "KeyV");
        const h = hudState(world);
        expect(h.dlqCount).toBe(dlq + 1n);
        expect(h.lastDlqReasonName).toBe("POISON_MARKED");
    });
});
