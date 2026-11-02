import { afterEach, describe, expect, test } from "bun:test";
import { type App, createApp, type World } from "@dylanebert/shallot";
import type { SimChannel } from "../src/host/channel";
import type { Request } from "../src/host/protocol";
import { FIXED_PER_TICK, IN_FLIGHT_MAX, MurmurationClockPlugin } from "../src/plugin/clock";
import { ZooHost, type ZooHostValue } from "../src/plugin/host";

interface Sent {
    request: Request;
    fixedTick: number;
}

let app: App | undefined;
afterEach(() => {
    app?.dispose();
    app = undefined;
});

/**
 * The clock alone, in front of a channel that records what it is sent. `answer` plays the server: when it returns true
 * the request is answered at once (the host's in-flight count goes back down), as a same-thread server would do.
 */
async function setup(answer: (request: Request) => boolean = () => false) {
    app = await createApp({ defaults: false, plugins: [MurmurationClockPlugin] });
    const world: World = app.world;
    const host: ZooHostValue = world.resource(ZooHost);
    const sent: Sent[] = [];
    const channel: SimChannel = {
        send(request) {
            sent.push({ request, fixedTick: world.time.fixedTick });
            if (request.type === "tick" && answer(request)) host.inFlight -= 1;
        },
        drain: () => [],
        ready: () => Promise.resolve(),
        close() {},
    };
    host.channel = channel;
    return { world, host, sent };
}

const run = (world: World, fixedTicks: number) => {
    for (let i = 0; i < fixedTicks; i++) world.tick();
};

describe("Murmuration/Clock", () => {
    // @spec NC-ZOO-VIEW-001
    test("a tick request on every third fixed tick, none in between, and no other request", async () => {
        const { world, host, sent } = await setup(() => true);
        run(world, 120);
        expect(FIXED_PER_TICK).toBe(3);
        expect(sent.length).toBe(40);
        for (const s of sent) {
            expect(s.request).toEqual({ type: "tick" });
            expect(s.fixedTick % 3).toBe(0);
        }
        expect(sent.map((s) => s.fixedTick)).toEqual(Array.from({ length: 40 }, (_, k) => 3 * (k + 1)));
        expect(host.skippedTicks).toBe(0);
        expect(host.inFlight).toBe(0);
        world.step(0); // no fixed tick completes: nothing is sent
        expect(sent.length).toBe(40);
    });

    // @spec NC-ZOO-VIEW-001
    test("at most two tick requests await their table: further fixed ticks send nothing and count a skipped tick", async () => {
        const { world, host, sent } = await setup(); // the server never answers
        expect(IN_FLIGHT_MAX).toBe(2);
        run(world, 12); // four candidate ticks
        expect(sent.length).toBe(2);
        expect(host.inFlight).toBe(2);
        expect(host.skippedTicks).toBe(2);
        run(world, 108);
        expect(sent.length).toBe(2);
        expect(host.skippedTicks).toBe(38);
    });

    // @spec NC-ZOO-VIEW-001
    test("a table that arrives frees a place: the next candidate tick is sent, not skipped", async () => {
        const { world, host, sent } = await setup();
        run(world, 9);
        expect(sent.length).toBe(2);
        expect(host.skippedTicks).toBe(1);
        host.inFlight -= 1; // what the upload system does for a table answering a tick
        run(world, 3);
        expect(sent.length).toBe(3);
        expect(host.inFlight).toBe(2);
        expect(host.skippedTicks).toBe(1);
        host.inFlight = 0;
        run(world, 6);
        expect(sent.length).toBe(5);
        expect(host.skippedTicks).toBe(1);
    });

    // @spec NC-ZOO-VIEW-001, NC-ZOO-VIEW-011
    test("while scrub mode is active no tick request is sent and no tick is counted as skipped; the clock resumes when it ends", async () => {
        const { world, host, sent } = await setup(() => true);
        run(world, 6);
        expect(sent.length).toBe(2);
        host.scrub.active = true;
        run(world, 60);
        expect(sent.length).toBe(2);
        expect(host.skippedTicks).toBe(0);
        host.scrub.active = false;
        run(world, 3);
        expect(sent.length).toBe(3);
    });

    // @spec NC-ZOO-VIEW-001, NC-ZOO-VIEW-015
    test("sends nothing before a channel exists and nothing after the server reported a fatal error", async () => {
        const { world, host, sent } = await setup(() => true);
        run(world, 3);
        expect(sent.length).toBe(1);
        host.fatal = "nz_create(0) returned 0";
        run(world, 30);
        expect(sent.length).toBe(1);
        host.fatal = undefined;
        host.channel = undefined;
        run(world, 30); // no channel: no throw, nothing sent
        expect(sent.length).toBe(1);
    });
});
