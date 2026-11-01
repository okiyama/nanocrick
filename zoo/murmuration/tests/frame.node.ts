import { expect, setDefaultTimeout, test } from "bun:test";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { captureTexture } from "@dylanebert/shallot/rendering";
import { TIMEOUT } from "@dylanebert/shallot/testing";
import { hudState } from "../src/plugin/hud";
import { FRAME_H, FRAME_W, withExhibit } from "./exhibit";
import { opaquePng, stats } from "./png";

setDefaultTimeout(TIMEOUT.node);

const OUT = `${import.meta.dir}/out`;
const GENESIS = `${import.meta.dir}/../public/genesis.bin`;

// @spec NC-ZOO-CONF-007, NC-ZOO-VIEW-001, NC-ZOO-VIEW-014
test("genesis plus three TICKs render a frame that is not a single color, with tick 3 on the HUD", async () => {
    await withExhibit(async ({ world, host, module, ticks, camera }) => {
        // genesis is batched, 256 SPAWNs then TICK k (NC-ZOO-VIEW-014, NC-ZOO-CONF-001): the clock continues from there
        const base = module().currentTick();
        ticks(9); // fixedTick 3, 6, 9 -> TICK 0, 1, 2
        world.step(0);
        const frame = await captureTexture(world, camera);
        expect(frame.width).toBe(FRAME_W);
        expect(frame.height).toBe(FRAME_H);
        mkdirSync(OUT, { recursive: true });
        writeFileSync(`${OUT}/frame.png`, opaquePng(frame.rgba, frame.width, frame.height));
        expect(stats(frame.rgba).distinctColors).toBeGreaterThan(1);

        expect(hudState(world).tick).toBe(base + 3n);

        // VIEW-014: the ingress log opens with the records of public/genesis.bin, then the three TICKs
        const genesis = new Uint8Array(readFileSync(GENESIS));
        expect(genesis.length % 128).toBe(0);
        const log = host.ingressLog.bytes();
        expect(log.length).toBe(genesis.length + 3 * 128);
        expect(log.subarray(0, genesis.length)).toEqual(genesis);
        for (let k = 0; k < 3; k++) {
            const rec = log.subarray(genesis.length + k * 128, genesis.length + (k + 1) * 128);
            expect(rec[22]).toBe(0xfc);
            expect(new DataView(rec.buffer, rec.byteOffset).getBigUint64(0, true)).toBe(base + BigInt(k));
        }

        // a second capture 60 sim ticks later, for a look at the flock after it has moved
        ticks(180);
        world.step(0);
        const later = await captureTexture(world, camera);
        writeFileSync(`${OUT}/frame-later.png`, opaquePng(later.rgba, later.width, later.height));
        expect(stats(later.rgba).distinctColors).toBeGreaterThan(1);
    });
});
