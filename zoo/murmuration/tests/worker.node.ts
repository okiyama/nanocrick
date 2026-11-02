import { expect, setDefaultTimeout, test } from "bun:test";
import { TIMEOUT } from "@dylanebert/shallot/testing";
import { openGpuApp } from "@dylanebert/shallot/testing/gpu";
import { WorkerChannel } from "../src/host/channel";
import { MurmurationConfig, MurmurationPlugin } from "../src/plugin";
import { IN_FLIGHT_MAX } from "../src/plugin/clock";
import { ZooHost } from "../src/plugin/host";
import { HudView, hudState } from "../src/plugin/hud";
import { UploadState } from "../src/plugin/upload";

setDefaultTimeout(TIMEOUT.node);

const sleep = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

/** The exhibit with its sim server in a real Worker (what the browser runs), without a capture texture. */
async function openWorkerExhibit(slotCount?: number) {
    return openGpuApp({
        plugins: [MurmurationPlugin],
        setup: (world) => {
            const config = world.resource(MurmurationConfig);
            config.host = "worker";
            if (slotCount !== undefined) config.slotCount = slotCount;
        },
    });
}

// @spec NC-ZOO-VIEW-015, NC-ZOO-VIEW-001, NC-ZOO-VIEW-004
test("through a real Worker: the first table is in before the scene is built, ticks are answered asynchronously with at most two awaiting a table, and each table is uploaded", async () => {
    const app = await openWorkerExhibit();
    try {
        const { world } = app;
        const host = world.resource(ZooHost);
        const upload = world.resource(UploadState);
        expect(host.channel).toBeInstanceOf(WorkerChannel);
        expect(host.status?.answers).toBe("create"); // the first table was taken before the scene was built
        expect(host.status!.slotCount).toBe(upload.slotCount);
        const firstTick = host.status!.tick;
        const writes = upload.writeBufferCalls;

        let waiting = 0;
        const deadline = Date.now() + 30_000;
        while (host.ticksDone < 12 && Date.now() < deadline) {
            world.step(1 / 60); // one frame: every third one asks for a sim tick
            waiting = Math.max(waiting, host.inFlight);
            await sleep(5); // the page does not wait for the worker; its replies arrive between frames
        }
        expect(host.ticksDone).toBeGreaterThanOrEqual(12);
        expect(waiting).toBeLessThanOrEqual(IN_FLIGHT_MAX);
        expect(host.status!.tick).toBeGreaterThanOrEqual(firstTick + 12n);
        expect(upload.writeBufferCalls - writes).toBeGreaterThanOrEqual(1);
        expect(upload.writeBufferCalls - writes).toBeLessThanOrEqual(host.ticksDone); // one write per table at most
        expect(host.tickMs).toBeGreaterThanOrEqual(0);
        // the page holds a module without a simulation
        expect("handle" in host.pageModule!).toBe(false);
        expect(host.pageModule!.groundZ(0, 0)).toBeGreaterThan(0);
    } finally {
        app.dispose();
    }
});

// @spec NC-ZOO-VIEW-015
test("through a real Worker: a refused nz_create is a fatal reply, the HUD shows its message and the page asks for nothing more", async () => {
    const app = await openWorkerExhibit(0);
    try {
        const { world } = app;
        const host = world.resource(ZooHost);
        expect(host.fatal).toMatch(/nz_create/);
        expect(world.resource(HudView).visible).toBe(true);
        expect(hudState(world).fatal).toBe(host.fatal);
        const channel = host.channel!;
        const sent: string[] = [];
        const send = channel.send.bind(channel);
        channel.send = (request) => (sent.push(request.type), send(request));
        for (let i = 0; i < 12; i++) world.tick();
        world.step(1 / 30);
        expect(sent).toEqual([]);
    } finally {
        app.dispose();
    }
});
