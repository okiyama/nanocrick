import { expect, setDefaultTimeout, test } from "bun:test";
import { TIMEOUT } from "@dylanebert/shallot/testing";
import { beat } from "../src/plugin/motion";
import { nightLevel } from "../src/plugin/sky";
import { UploadState } from "../src/plugin/upload";
import { withExhibit } from "./exhibit";
import { instanceSets } from "./sets";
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
        world.step(1 / 240); // a quarter of a fixed tick of presentation time: t_table is not zero
        expect(writes.length - baseWrites).toBe(1);
        expect(state.writeBufferCalls - baseCalls).toBe(1);
        expect(state.tTable).toBe(world.time.elapsed); // the presentation time at which the newest table was uploaded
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

const clamp01 = (v: number) => Math.max(0, Math.min(1, v));

// @spec NC-ZOO-VIEW-004
test("every frame sets alpha = clamp((time − t_table) / 0.05, 0, 1) with t_table the presentation time of the newest table's upload; a frame without a table leaves t_table alone", async () => {
    await withExhibit(({ world, ticks }) => {
        const state = world.resource(UploadState);
        ticks(3);
        world.step(0); // the table is uploaded at presentation time 0
        expect(state.tTable).toBe(0);
        expect(state.alpha).toBe(0);

        // no fixed tick completes in these frames (fixed ticks 4 and 5 only): alpha climbs with presentation time
        for (const dt of [0.01, 0.004, 0.02]) {
            world.step(dt);
            expect(state.tTable, `dt ${dt}`).toBe(0);
            expect(state.alpha, `dt ${dt}`).toBeCloseTo(clamp01((world.time.elapsed - state.tTable) / 0.05), 9);
        }
        expect(world.time.fixedTick).toBe(5);
        expect(state.alpha).toBeGreaterThan(0.6);
        expect(state.alpha).toBeLessThan(0.7);

        // fixed tick 6 completes a sim tick: its table is uploaded in this frame and alpha restarts from zero
        world.step(0.05);
        expect(world.time.fixedTick).toBeGreaterThanOrEqual(6);
        expect(state.tTable).toBe(world.time.elapsed);
        expect(state.alpha).toBe(0);

        world.step(1 / 120); // half a fixed tick of leftover: alpha moves without a table
        expect(state.alpha).toBeCloseTo(clamp01((world.time.elapsed - state.tTable) / 0.05), 9);
        expect(state.alpha).toBeGreaterThan(0);
    });
});

// @spec NC-ZOO-VIEW-004, NC-ZOO-VIEW-017
test("every frame the material row of each of the three instance sets receives curr_half, alpha = clamp((time − t_table) / 0.05, 0, 1), the presentation time, the beat and the night level", async () => {
    await withExhibit(({ world, ticks }) => {
        const state = world.resource(UploadState);
        world.step(0);
        const sets = instanceSets(world);
        expect(sets.length).toBe(3);
        const check = (label: string) => {
            const t = world.time;
            for (const set of sets) {
                const row = set.params()!;
                expect(row.currHalf, `${label} curr_half`).toBe(state.currHalf);
                expect(row.alpha, `${label} alpha`).toBeCloseTo(clamp01((t.elapsed - state.tTable) / 0.05), 5);
                expect(row.time, `${label} time`).toBeCloseTo(t.elapsed, 4);
                expect(row.beat, `${label} beat`).toBeCloseTo(beat(t.elapsed), 4);
                expect(row.night, `${label} night`).toBeCloseTo(nightLevel(t.elapsed), 5);
            }
        };
        check("first frame");
        let previous = world.time.elapsed;
        for (let i = 0; i < 3; i++) {
            world.step(0.004); // less than one fixed tick: time advances, no sim tick completes
            expect(world.time.elapsed).toBeGreaterThan(previous);
            previous = world.time.elapsed;
            check(`frame ${i + 1}`);
        }
        const half = state.currHalf;
        ticks(3); // one sim tick
        world.step(0);
        expect(state.currHalf).toBe(half === 0 ? 1 : 0);
        check("after a sim tick");
        world.step(0.3); // the beat has moved on: it is not a constant
        check("after 0.3 s");
        expect(sets[0]!.params()!.beat).toBeLessThan(1);
    });
});
