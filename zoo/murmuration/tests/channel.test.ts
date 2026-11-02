import { describe, expect, test } from "bun:test";
import { DirectChannel, defaultHost, firstReply, openChannel, WorkerChannel } from "../src/host/channel";
import { transferables } from "../src/host/protocol";
import { SimServer } from "../src/host/sim-server";
import { genesisBytes } from "./helpers";
import { SLOTS } from "./server";
import { table } from "./replies";

const createRequest = (slotCount = SLOTS) => ({ type: "create" as const, slotCount, genesis: genesisBytes().slice().buffer });

describe("the same-thread channel", () => {
    // @spec NC-ZOO-VIEW-015
    test("send serves the request at once and queues its replies; drain hands them over once, oldest first", async () => {
        const channel = new DirectChannel(await SimServer.load());
        expect(channel.drain()).toEqual([]);
        channel.send(createRequest());
        channel.send({ type: "tick" });
        channel.send({ type: "hud", shown: true }); // no reply of its own
        const replies = channel.drain();
        expect(replies.map((r) => r.type)).toEqual(["table", "table"]);
        expect(replies.map((r) => (r as { answers: string }).answers)).toEqual(["create", "tick"]);
        expect(channel.drain()).toEqual([]);
        expect(channel.server.hudShown).toBe(true);
        channel.close();
    });

    // @spec NC-ZOO-VIEW-015
    test("ready resolves at once when a reply is queued and otherwise when the next one arrives", async () => {
        const channel = new DirectChannel(await SimServer.load());
        let woke = false;
        const waiting = channel.ready().then(() => void (woke = true));
        await Promise.resolve();
        expect(woke).toBe(false);
        channel.send(createRequest());
        await waiting;
        expect(woke).toBe(true);
        await channel.ready(); // a reply is queued: immediate
        channel.close();
    });

    // @spec NC-ZOO-VIEW-015
    test("after close a request is ignored and nothing is queued", async () => {
        const channel = new DirectChannel(await SimServer.load());
        channel.close();
        channel.send(createRequest());
        expect(channel.drain()).toEqual([]);
        expect(channel.server.module).toBeUndefined();
    });

    // @spec NC-ZOO-VIEW-015
    test("firstReply waits for the answer to create: a table, or the fatal reply of a refused nz_create", async () => {
        const ok = new DirectChannel(await SimServer.load());
        ok.send(createRequest());
        expect((await firstReply(ok)).type).toBe("table");
        const refused = new DirectChannel(await SimServer.load());
        refused.send(createRequest(0));
        const reply = await firstReply(refused);
        expect(reply).toMatchObject({ type: "fatal" });
        expect((reply as { message: string }).message).toMatch(/nz_create/);
        ok.close();
        refused.close();
    });
});

describe("choosing a host", () => {
    // @spec NC-ZOO-VIEW-015
    test("a Web Worker where the platform has one, the page otherwise", () => {
        const real = globalThis.Worker;
        try {
            expect(defaultHost()).toBe("worker");
            (globalThis as { Worker?: unknown }).Worker = undefined;
            expect(defaultHost()).toBe("direct");
        } finally {
            globalThis.Worker = real;
        }
    });

    // @spec NC-ZOO-VIEW-015
    test("when the Worker cannot be constructed the page uses the same-thread channel", async () => {
        const real = globalThis.Worker;
        globalThis.Worker = class {
            constructor() {
                throw new Error("workers are blocked here");
            }
        } as unknown as typeof Worker;
        try {
            const channel = await openChannel("worker");
            expect(channel).toBeInstanceOf(DirectChannel);
            channel.send(createRequest());
            expect((await firstReply(channel)).type).toBe("table");
            channel.close();
        } finally {
            globalThis.Worker = real;
        }
    });

    // @spec NC-ZOO-VIEW-015
    test("the configured host is the one opened: a Worker channel for worker, a same-thread channel for direct", async () => {
        const worker = await openChannel("worker");
        expect(worker).toBeInstanceOf(WorkerChannel);
        worker.close();
        const direct = await openChannel("direct");
        expect(direct).toBeInstanceOf(DirectChannel);
        direct.close();
    });
});

describe("byte payloads", () => {
    // @spec NC-ZOO-VIEW-015
    test("the transfer list of a message is exactly its byte payload: the genesis, an imported image, a table, a frame, a file", () => {
        const bytes = new ArrayBuffer(8);
        expect(transferables({ type: "create", slotCount: 4, genesis: bytes })).toEqual([bytes]);
        expect(transferables({ type: "import", bytes })).toEqual([bytes]);
        expect(transferables({ type: "scrubFrame", tick: 1n, bytes })).toEqual([bytes]);
        expect(transferables({ type: "file", name: "x", bytes })).toEqual([bytes]);
        const t = table();
        expect(transferables(t)).toEqual([t.bytes]);
        for (const message of [{ type: "tick" }, { type: "hud", shown: true }, { type: "drill" }, { type: "fatal", message: "x" }] as const)
            expect(transferables(message)).toEqual([]);
    });
});
