import { expect, setDefaultTimeout, test } from "bun:test";
import { TIMEOUT } from "@dylanebert/shallot/testing";
import { UploadState } from "../src/plugin/upload";
import { withExhibit } from "./exhibit";
import { spyTableWrites } from "./spy";

setDefaultTimeout(TIMEOUT.node);

// @spec NC-ZOO-VIEW-004
test("one table writeBuffer per frame that completed sim ticks, into the half that becomes curr, verbatim", async () => {
    await withExhibit((x) => {
        const { world, ticks } = x;
        const state = world.resource(UploadState);
        const writes = spyTableWrites(x);
        const tableBytes = x.module().slotCount * 64;
        const baseCalls = state.writeBufferCalls;
        const baseWrites = writes.length;
        const firstHalf = state.currHalf;

        ticks(3); // one sim tick
        world.step(0);
        expect(writes.length - baseWrites).toBe(1);
        expect(state.writeBufferCalls - baseCalls).toBe(1);
        expect(state.currHalf).toBe(firstHalf === 0 ? 1 : 0);
        const w1 = writes[baseWrites]!;
        expect(w1.offset).toBe(state.currHalf * tableBytes);
        expect(w1.bytes).toEqual(new Uint8Array(x.module().table()));

        world.step(0); // no sim tick completed: no table write, same half
        expect(writes.length - baseWrites).toBe(1);
        expect(state.currHalf).toBe(firstHalf === 0 ? 1 : 0);

        ticks(6); // two sim ticks in one frame: only the newest table is uploaded
        world.step(0);
        expect(writes.length - baseWrites).toBe(2);
        expect(state.writeBufferCalls - baseCalls).toBe(2);
        expect(state.currHalf).toBe(firstHalf);
        const w2 = writes[baseWrites + 1]!;
        expect(w2.offset).toBe(state.currHalf * tableBytes);
        expect(w2.bytes).toEqual(new Uint8Array(x.module().table()));
        expect(w2.buffer).toBe(w1.buffer); // the bound buffer's identity never changes
    });
});

// @spec NC-ZOO-VIEW-004
test("every frame sets alpha = ((fixedTick mod 3) + fixedAlpha) / 3", async () => {
    await withExhibit(({ world, ticks }) => {
        const state = world.resource(UploadState);
        for (const n of [1, 2, 3, 4, 5]) {
            ticks(n);
            world.step(0);
            const t = world.time;
            expect(state.alpha).toBeCloseTo(((t.fixedTick % 3) + t.fixedAlpha) / 3, 6);
        }
        world.step(1 / 120); // half a fixed tick of leftover: alpha moves without a table write
        const t = world.time;
        expect(state.alpha).toBeCloseTo(((t.fixedTick % 3) + t.fixedAlpha) / 3, 6);
    });
});
