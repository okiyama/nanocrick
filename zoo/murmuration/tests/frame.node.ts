import { expect, setDefaultTimeout, test } from "bun:test";
import { mkdirSync, writeFileSync } from "node:fs";
import { captureTexture } from "@dylanebert/shallot/rendering";
import { TIMEOUT } from "@dylanebert/shallot/testing";
import { CameraView } from "../src/plugin/camera-system";
import { hudState } from "../src/plugin/hud";
import { RECORD_BYTES } from "../src/sim/module";
import { FRAME_H, FRAME_W, withExhibit } from "./exhibit";
import { differing, showTables, StillRig } from "./frames";
import { genesisBytes } from "./helpers";
import { opaquePng, stats } from "./png";

setDefaultTimeout(TIMEOUT.node);

const OUT = `${import.meta.dir}/out`;

// @spec NC-ZOO-CONF-007, NC-ZOO-VIEW-001, NC-ZOO-VIEW-014
test("a frame before the genesis and a frame after the genesis and three TICKs, both at presentation time 0, differ in at least 2 % of the pixels by at least 16 in a channel; the second is not a single colour and the HUD reports the expected tick", async () => {
    const genesis = genesisBytes(); // the page module's generator, as the page uses it
    expect(genesis.length % RECORD_BYTES).toBe(0);
    // an explicit empty genesis: the exhibit starts with an empty table
    await withExhibit(
        async ({ world, server, module, ticks, camera }) => {
            expect(world.time.elapsed).toBe(0); // the presentation time parameter stays frozen at 0 for both captures
            world.step(0);
            const before = await captureTexture(world, camera);
            expect(module().currentTick()).toBe(0n);
            expect(server.ingressLog.length).toBe(0);

            // white-box: the records go to the sim server directly, as a client of the channel that had sent them would
            for (let at = 0; at < genesis.length; at += RECORD_BYTES) server.ingest(genesis.subarray(at, at + RECORD_BYTES));
            const base = module().currentTick(); // the batched genesis ends with TICK G - 1 (NC-ZOO-VIEW-014, NC-ZOO-CONF-001)
            expect(base).toBeGreaterThan(0n);
            ticks(9); // fixedTick 3, 6, 9 -> three TICKs
            world.step(0);
            expect(world.time.elapsed).toBe(0);
            const after = await captureTexture(world, camera);
            expect(after.width).toBe(FRAME_W);
            expect(after.height).toBe(FRAME_H);

            mkdirSync(OUT, { recursive: true });
            writeFileSync(`${OUT}/frame.png`, opaquePng(after.rgba, after.width, after.height));
            writeFileSync(`${OUT}/frame-before-genesis.png`, opaquePng(before.rgba, before.width, before.height));

            expect(stats(after.rgba).distinctColors).toBeGreaterThan(1);
            expect(hudState(world).tick).toBe(base + 3n);
            expect(differing(before, after, 16)).toBeGreaterThanOrEqual(0.02 * FRAME_W * FRAME_H);

            // VIEW-014: the ingress log is the records of the generated genesis, then the three TICKs
            const log = server.ingressLog.bytes();
            expect(log.length).toBe(genesis.length + 3 * RECORD_BYTES);
            expect(log.subarray(0, genesis.length)).toEqual(genesis);
            for (let k = 0; k < 3; k++) {
                const rec = log.subarray(genesis.length + k * RECORD_BYTES, genesis.length + (k + 1) * RECORD_BYTES);
                expect(rec[22]).toBe(0xfc);
                expect(new DataView(rec.buffer, rec.byteOffset).getBigUint64(0, true)).toBe(base + BigInt(k));
            }

            // a second capture 60 sim ticks later, for a look at the flock after it has moved
            ticks(180);
            world.step(0);
            const later = await captureTexture(world, camera);
            writeFileSync(`${OUT}/frame-later.png`, opaquePng(later.rgba, later.width, later.height));
            expect(stats(later.rgba).distinctColors).toBeGreaterThan(1);

            // a capture once the camera has settled on the flock: virtual time runs at 60x for a few frames (the lag
            // time constants run from 1.5 s to 10 s), so the eased centre and spread have caught up with their targets
            world.setTimeScale(60);
            for (let i = 0; i < 6; i++) world.step(1 / 15);
            world.setTimeScale(1);
            const settled = await captureTexture(world, camera);
            writeFileSync(`${OUT}/frame-settled.png`, opaquePng(settled.rgba, settled.width, settled.height));
            expect(stats(settled.rgba).distinctColors).toBeGreaterThan(1);
        },
        { genesis: new Uint8Array(0) },
    );
});

// @spec NC-ZOO-VIEW-018, NC-ZOO-VIEW-007
test("the garden: the genesis' bugs are drawn over the flowers, so a still view from the hillside differs from the same table without its bugs; the picture is written to tests/out/frame-garden.png", async () => {
    await withExhibit(async (x) => {
        const { world, camera, module, ticks } = x;
        ticks(300); // five seconds of sim time: the bugs have left their genesis scatter and follow the hill
        world.step(0);
        const table = new Uint8Array(module().table());
        // the same table with the ALIVE bit of every bug cleared (the test, unlike the exhibit, may write slot bytes)
        const words = new Uint32Array(table.buffer.slice(0));
        let bugs = 0;
        for (let slot = 0; slot < module().slotCount; slot++)
            if ((words[slot * 16 + 6]! & 0xffff) === 2 && (words[slot * 16 + 7]! & 1) === 1) {
                words[slot * 16 + 7] = words[slot * 16 + 7]! & ~1;
                bugs++;
            }
        expect(bugs).toBe(512);
        const withoutBugs = new Uint8Array(words.buffer);

        // a low pose on the hill's south side, looking up across the garden toward the summit
        const pose = { eye: [3.5, 5.3, 8.5] as [number, number, number], centre: [-0.5, 4.2, 1.5] as [number, number, number], up: [0, 1, 0] as [number, number, number], fov: 50 };
        world.resource(CameraView).rig = new StillRig(pose);
        const dressed = await showTables(x, table, table);
        const bare = await showTables(x, withoutBugs, withoutBugs);
        mkdirSync(OUT, { recursive: true });
        writeFileSync(`${OUT}/frame-garden.png`, opaquePng(dressed.rgba, dressed.width, dressed.height));
        writeFileSync(`${OUT}/frame-garden-bare.png`, opaquePng(bare.rgba, bare.width, bare.height));
        expect(stats(dressed.rgba).distinctColors).toBeGreaterThan(1);
        expect(differing(dressed, bare, 8)).toBeGreaterThan(150);
        expect(camera).toBeGreaterThanOrEqual(0);
    });
});
