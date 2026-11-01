import { expect, setDefaultTimeout, test } from "bun:test";
import { captureTexture } from "@dylanebert/shallot/rendering";
import { TIMEOUT } from "@dylanebert/shallot/testing";
import { Cmd, Ingest } from "../src/sim/module";
import { withExhibit } from "./exhibit";
import { stats } from "./png";

setDefaultTimeout(TIMEOUT.node);

// @spec NC-ZOO-VIEW-005
test("instances whose ALIVE bit is clear collapse: despawning every boid changes the frame and removes the boid pixels", async () => {
    await withExhibit(async ({ world, module, ticks, camera }) => {
        ticks(6);
        world.step(0);
        const m = module();
        expect(m.alive(0)).toBeGreaterThan(0);
        const withBoids = await captureTexture(world, camera);

        // despawn every alive slot as player 1 at the current tick (the test, unlike the exhibit, may read slot bytes:
        // state_flags is word 7 of a 16-word slot, ALIVE is bit 0)
        const words = new Uint32Array(m.table().slice().buffer);
        const alive: number[] = [];
        for (let slot = 0; slot < m.slotCount; slot++) if ((words[slot * 16 + 7]! & 1) === 1) alive.push(slot);
        // a tick's input-log bucket holds 256 commands (NC-ZOO-RB-001) and genesis spawns 6,000 boids
        // (NC-ZOO-CONF-001), so the despawns go in batches of 256, one sim tick apart
        for (let from = 0; from < alive.length; from += 256) {
            for (const slot of alive.slice(from, from + 256)) {
                m.encodeCommand(Cmd.Despawn, slot, slot, 1, m.currentTick(), 0, 0, 0, 0, 0, 0, 0);
                expect(m.ingest(), `DESPAWN slot ${slot}`).toBe(Ingest.Applied);
            }
            ticks(3);
        }
        expect(m.alive(0) + m.alive(1) + m.alive(2)).toBe(0);
        ticks(3);
        world.step(0);
        const without = await captureTexture(world, camera);

        let diff = 0;
        for (let i = 0; i < withBoids.rgba.length; i++) if (withBoids.rgba[i] !== without.rgba[i]) diff++;
        expect(diff).toBeGreaterThan(1000);
        expect(stats(without.rgba).distinctColors).toBeLessThan(stats(withBoids.rgba).distinctColors);
    });
});
