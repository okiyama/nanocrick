import { afterEach, describe, expect, test } from "bun:test";
import { type App, createApp, type World } from "@dylanebert/shallot";
import type { SimChannel } from "../src/host/channel";
import type { Request } from "../src/host/protocol";
import { CameraRig, CameraView, type FlockStats } from "../src/plugin/camera";
import { FileIo } from "../src/plugin/files";
import { ZooHost, type ZooHostValue } from "../src/plugin/host";
import { HudView } from "../src/plugin/hud";
import { alphaAt, type FrameValues, presentationTime, receive, TABLE_PERIOD_S, UploadState } from "../src/plugin/upload";
import { event, frame, type Reply, stat, status, table } from "./replies";

let app: App | undefined;
afterEach(() => {
    app?.dispose();
    app = undefined;
});

/** The upload system's intake alone: a world with no GPU, in front of a channel whose replies the test queues. */
async function setup() {
    app = await createApp({ defaults: false, plugins: [] });
    const world: World = app.world;
    const host: ZooHostValue = world.resource(ZooHost);
    const incoming: Reply[] = [];
    const sent: Request[] = [];
    const channel: SimChannel = {
        send: (request) => void sent.push(request),
        drain: () => incoming.splice(0),
        ready: () => Promise.resolve(),
        close() {},
    };
    host.channel = channel;
    const upload = world.resource(UploadState);
    return { world, host, upload, incoming, sent };
}

describe("alpha", () => {
    // @spec NC-ZOO-VIEW-004
    test("alpha = clamp((time − t_table) / 0.05, 0, 1)", () => {
        expect(TABLE_PERIOD_S).toBe(0.05);
        expect(alphaAt(0, 0)).toBe(0);
        expect(alphaAt(0.025, 0)).toBeCloseTo(0.5, 12);
        expect(alphaAt(10.0125, 10)).toBeCloseTo(0.25, 9);
        expect(alphaAt(0.05, 0)).toBeCloseTo(1, 12);
        expect(alphaAt(3, 0)).toBe(1); // a slow server: the last table holds
        expect(alphaAt(0.5, 1)).toBe(0); // never negative
    });
});

describe("the intake of replies", () => {
    // @spec NC-ZOO-VIEW-004, NC-ZOO-VIEW-001
    test("a table answering a tick frees one place in flight, counts a completed sim tick, takes the server's tick time and updates the mirror without keeping the bytes", async () => {
        const { world, host, incoming } = await setup();
        host.inFlight = 2;
        incoming.push(table({ tick: 31n, epoch: 1n, tickMs: 4.5, dlqCount: 7n, lastDlqReason: 1, windowLow: 3n, windowHigh: 31n, audioDropped: 2n, logBase: 5, verifyLine: "v", stateRootHex: "ab", imageAvailable: true, slotCount: 4 }));
        receive(world);
        expect(host.inFlight).toBe(1);
        expect(host.ticksDone).toBe(1);
        expect(host.tickMs).toBe(4.5);
        expect(host.status).toMatchObject({
            tick: 31n, epoch: 1n, dlqCount: 7n, lastDlqReason: 1, windowLow: 3n, windowHigh: 31n, audioDropped: 2n, logBase: 5,
            verifyLine: "v", stateRootHex: "ab", imageAvailable: true, slotCount: 4, alive: [10, 1, 2, 3],
        });
        expect(host.status!.stats.length).toBe(5);
        expect("bytes" in host.status!).toBe(false);
        expect("audio" in host.status!).toBe(false);
        incoming.push(table({ tick: 32n }), table({ tick: 33n }));
        receive(world);
        expect(host.inFlight).toBe(0); // never below zero
        expect(host.ticksDone).toBe(3);
        expect(host.status!.tick).toBe(33n);
    });

    // @spec NC-ZOO-VIEW-004
    test("a table answering something else leaves the in-flight count and the tick time alone", async () => {
        const { world, host, incoming } = await setup();
        host.inFlight = 1;
        incoming.push(table({ answers: "action", tickMs: 0 }), table({ answers: "scrub" }));
        receive(world);
        expect(host.inFlight).toBe(1);
        expect(host.ticksDone).toBe(0);
        expect(host.tickMs).toBe(0);
    });

    // @spec NC-ZOO-VIEW-004
    test("of several tables that arrived since the last frame the newest becomes the pending upload; the audio events of all are queued in order", async () => {
        const { world, host, upload, incoming } = await setup();
        incoming.push(
            table({ tick: 1n, audio: [event(1), event(2)] }, 1),
            table({ tick: 2n, audio: [] }, 2),
            table({ tick: 3n, audio: [event(3)] }, 3),
        );
        receive(world);
        expect(upload.pending?.kind).toBe("table");
        expect(new Uint8Array(upload.pending!.bytes)[0]).toBe(3);
        expect(host.audio.map((e) => e.sourceEntityId)).toEqual([1, 2, 3]);
        expect(host.status!.tick).toBe(3n);
    });

    // @spec NC-ZOO-VIEW-004
    test("a status reply updates the mirror only: no upload, no audio, no tick counted", async () => {
        const { world, host, upload, incoming } = await setup();
        incoming.push(status({ tick: 9n, dlqCount: 1n, lastDlqReason: 1, verifyLine: "no committed image yet" }));
        receive(world);
        expect(upload.pending).toBeUndefined();
        expect(host.audio).toEqual([]);
        expect(host.ticksDone).toBe(0);
        expect(host.status).toMatchObject({ tick: 9n, dlqCount: 1n, lastDlqReason: 1, verifyLine: "no committed image yet" });
    });

    // @spec NC-ZOO-VIEW-021
    test("the newest table's all-birds statistics go to the camera once per intake", async () => {
        const { world, incoming } = await setup();
        const observed: unknown[] = [];
        const rig = new CameraRig([0, 0, 0], 2);
        rig.observe = (stats) => void observed.push(stats);
        world.resource(CameraView).rig = rig;
        incoming.push(table({ tick: 1n }), table({ tick: 2n }));
        receive(world);
        expect(observed.length).toBe(1);
        expect(observed[0]).toEqual({ n: 10, cx: 1_000_000, cy: 2_000_000, cz: 3_000_000, r: 4_000_000 });
        receive(world); // nothing new: nothing observed
        expect(observed.length).toBe(1);
    });

    // @spec NC-ZOO-VIEW-021
    test("the camera is fed the newest table's statistic of the flock the interest schedule names at the presentation time, and the followed flock is kept for the HUD", async () => {
        const { world, incoming } = await setup();
        const observed: FlockStats[] = [];
        const rig = new CameraRig([0, 0, 0], 2);
        rig.observe = (stats) => void observed.push(stats);
        world.resource(CameraView).rig = rig;
        const flocks = [100, 200, 300, 400, 1000].map((n, i) => stat(n, 1_000_000 * (i + 1), 2_000_000 * (i + 1), 3_000_000 * (i + 1), 4_000_000 + i));
        const round: [number, number, string][] = [
            [0, 4, "all birds"], [74.9, 4, "all birds"], [75, 0, "starlings"], [150, 4, "all birds"], [225, 1, "swifts"],
            [300, 4, "all birds"], [375, 2, "finches"], [450, 4, "all birds"], [525, 3, "gulls"], [600, 4, "all birds"],
        ];
        expect(world.resource(CameraView).following).toEqual({ index: 4, name: "all birds" }); // before the first table
        for (const [time, index, name] of round) {
            incoming.push(table({ stats: flocks }));
            receive(world, time);
            expect(observed[observed.length - 1], `time ${time}`).toEqual(flocks[index]);
            expect({ ...world.resource(CameraView).following } as { index: number; name: string }, `time ${time}`).toEqual({ index, name });
        }
        expect(observed.length).toBe(round.length); // once per intake
    });

    // @spec NC-ZOO-VIEW-021
    test("a species segment whose statistic counts fewer than 32 birds feeds the camera the statistic of all birds", async () => {
        const { world, incoming } = await setup();
        const observed: FlockStats[] = [];
        const rig = new CameraRig([0, 0, 0], 2);
        rig.observe = (stats) => void observed.push(stats);
        world.resource(CameraView).rig = rig;
        const flocks = [31, 32, 0, 5, 500].map((n, i) => stat(n, 1_000_000 * (i + 1), 0, 0, 1_000_000));
        for (const [time, index, name] of [[75, 4, "all birds"], [225, 1, "swifts"], [375, 4, "all birds"], [525, 4, "all birds"]] as const) {
            incoming.push(table({ stats: flocks }));
            receive(world, time);
            expect(observed[observed.length - 1], `time ${time}`).toEqual(flocks[index]);
            expect(String(world.resource(CameraView).following.name), `time ${time}`).toBe(name);
        }
    });

    // @spec NC-ZOO-VIEW-021, NC-ZOO-VIEW-024
    test("the schedule's time is the presentation time the upload system published, and before any frame has published, the engine's clock", async () => {
        const { world, upload, incoming } = await setup();
        world.resource(CameraView).rig = new CameraRig([0, 0, 0], 2);
        const flocks = [100, 200, 300, 400, 1000].map((n) => stat(n));
        expect(presentationTime(world)).toBe(world.time.elapsed);
        expect(world.time.elapsed).toBe(0);
        incoming.push(table({ stats: flocks }));
        receive(world);
        expect(world.resource(CameraView).following.name).toBe("all birds");
        upload.frame = { time: 80 } as FrameValues; // the frame the upload system published, at presentation time 80 s
        expect(presentationTime(world)).toBe(80);
        incoming.push(table({ stats: flocks }));
        receive(world);
        expect(world.resource(CameraView).following.name).toBe("starlings");
    });

    // @spec NC-ZOO-VIEW-011
    test("while scrub mode is active a scrubFrame becomes the pending upload and sets the scrub tick; a table updates the mirror but is not uploaded", async () => {
        const { world, host, upload, incoming } = await setup();
        host.scrub.active = true;
        const pending = () => upload.pending?.kind;
        incoming.push(frame(7n, 7));
        receive(world);
        expect(pending()).toBe("frame");
        expect(host.scrub.tick).toBe(7n);
        upload.pending = undefined;
        incoming.push(table({ tick: 12n, answers: "action" }));
        receive(world);
        expect(pending()).toBeUndefined(); // the world keeps showing the ring slot
        expect(host.status!.tick).toBe(12n); // the HUD still follows the live tick
        incoming.push(table({ tick: 13n }), frame(6n, 6));
        receive(world);
        expect(pending()).toBe("frame"); // the in-flight tick's table does not replace the frame that follows it
        expect(host.inFlight).toBe(0);
    });

    // @spec NC-ZOO-VIEW-011
    test("a scrubFrame that arrives after scrub mode ended is ignored; the table that follows it is uploaded", async () => {
        const { world, host, upload, incoming } = await setup();
        host.scrub.active = false;
        incoming.push(frame(7n, 7), table({ tick: 14n, answers: "scrub" }, 9));
        receive(world);
        expect(upload.pending?.kind).toBe("table");
        expect(new Uint8Array(upload.pending!.bytes)[0]).toBe(9);
        expect(host.scrub.tick).not.toBe(7n);
    });

    // @spec NC-ZOO-VIEW-012, NC-ZOO-VIEW-013
    test("the table that answers an import or a restore drill ends scrub mode on the page; a refused import (a status) does not", async () => {
        for (const answers of ["import", "drill"] as const) {
            const { world, host, upload, incoming } = await setup();
            host.scrub.active = true;
            incoming.push(status({ answers: "import", verifyLine: "import refused" }));
            receive(world);
            expect(host.scrub.active).toBe(true);
            incoming.push(table({ answers }, 5));
            receive(world);
            expect(host.scrub.active, answers).toBe(false);
            expect(upload.pending?.kind, answers).toBe("table"); // the restored table is shown
            app?.dispose();
            app = undefined;
        }
    });

    // @spec NC-ZOO-VIEW-012
    test("a file reply goes to the file seam under its name", async () => {
        const { world, incoming } = await setup();
        const saved: { name: string; bytes: Uint8Array }[] = [];
        world.resource(FileIo).save = (name, bytes) => void saved.push({ name, bytes: bytes.slice() });
        incoming.push({ type: "file", name: "murmuration-epoch-3.bin", bytes: new Uint8Array([1, 2, 3]).buffer });
        receive(world);
        expect(saved).toEqual([{ name: "murmuration-epoch-3.bin", bytes: new Uint8Array([1, 2, 3]) }]);
    });

    // @spec NC-ZOO-VIEW-015
    test("a fatal reply puts its message on the mirror and shows the HUD, and the host sends no further request", async () => {
        const { world, host, incoming, sent } = await setup();
        host.send({ type: "tick" });
        expect(sent.length).toBe(1);
        incoming.push({ type: "fatal", message: "nz_create(0) returned 0" });
        receive(world);
        expect(host.fatal).toBe("nz_create(0) returned 0");
        expect(world.resource(HudView).visible).toBe(true);
        host.send({ type: "tick" });
        host.send({ type: "hud", shown: false });
        host.send({ type: "exportImage" });
        expect(sent.length).toBe(1);
    });

    // @spec NC-ZOO-VIEW-015
    test("the host counts a tick request in flight when it sends it", async () => {
        const { host, sent } = await setup();
        host.send({ type: "tick" });
        host.send({ type: "action", kind: "poison", airPoint: { x: 0, y: 0, z: 0 } });
        expect(host.inFlight).toBe(1);
        expect(sent.map((r) => r.type)).toEqual(["tick", "action"]);
    });

    // @spec NC-ZOO-VIEW-004
    test("an intake with nothing queued changes nothing", async () => {
        const { world, host, upload } = await setup();
        receive(world);
        expect(host.status).toBeUndefined();
        expect(upload.pending).toBeUndefined();
    });
});
