import { expect, setDefaultTimeout, test } from "bun:test";
import { DirectChannel, type SimChannel, WorkerChannel } from "../src/host/channel";
import { SimServer } from "../src/host/sim-server";
import type { Reply, Request, TableReply } from "../src/host/protocol";
import { genesisBytes } from "./helpers";
import { AIR, SLOTS } from "./server";

setDefaultTimeout(60_000);

/** Wait until `channel` has delivered `count` replies in all; resolves with them in arrival order. */
async function collect(channel: SimChannel, count: number): Promise<Reply[]> {
    const replies: Reply[] = [];
    const deadline = Date.now() + 45_000;
    for (;;) {
        replies.push(...channel.drain());
        if (replies.length >= count) return replies;
        if (Date.now() > deadline) throw new Error(`only ${replies.length} of ${count} replies arrived`);
        await Promise.race([channel.ready(), new Promise((resolve) => setTimeout(resolve, 100))]);
    }
}

const TICKS = 24;

/**
 * The request sequence of the parity run: create, 24 ticks with four commands among them (one of them a poison record),
 * the HUD switched on part-way (so the state_root rides the later replies) and a scrub excursion.
 */
function script(): Request[] {
    const requests: Request[] = [{ type: "create", slotCount: SLOTS, genesis: genesisBytes().slice().buffer }];
    for (let i = 0; i < TICKS; i++) {
        requests.push({ type: "tick" });
        if (i === 3) requests.push({ type: "action", kind: "spawnBoids", airPoint: AIR });
        if (i === 7) requests.push({ type: "action", kind: "spawnPredator", airPoint: AIR });
        if (i === 9) requests.push({ type: "hud", shown: true });
        if (i === 11) requests.push({ type: "action", kind: "poison", airPoint: AIR });
        if (i === 15) requests.push({ type: "action", kind: "pulse", airPoint: AIR });
        if (i === 19) requests.push({ type: "scrub", op: "enter" }, { type: "scrub", op: "left" }, { type: "scrub", op: "exit" });
    }
    return requests;
}

/** One reply per request but `hud`: `create`, the ticks, the four actions, and the scrub's two frames and live table. */
const EXPECTED_REPLIES = 1 + TICKS + 4 + 3;

const sameBytes = (a: ArrayBuffer, b: ArrayBuffer) => Buffer.compare(new Uint8Array(a), new Uint8Array(b)) === 0;

/** A reply without its byte payload and without the wall-clock `tickMs`, bigints as strings, for comparison. */
function comparable(reply: Reply): unknown {
    const { bytes: _bytes, tickMs: _tickMs, ...rest } = reply as Reply & { bytes?: ArrayBuffer; tickMs?: number };
    return JSON.parse(JSON.stringify(rest, (_k, v) => (typeof v === "bigint" ? `${v}n` : v)));
}

const bytesOf = (reply: Reply): ArrayBuffer | undefined => (reply as { bytes?: ArrayBuffer }).bytes;

// @spec NC-ZOO-CONF-009, NC-ZOO-VIEW-015
test("the same genesis and the same request sequence through a real Worker and through the same-thread channel yield byte-identical tables for every tick", async () => {
    const direct = new DirectChannel(await SimServer.load());
    const worker = new WorkerChannel();
    try {
        for (const request of script()) {
            // each channel gets its own copy of a byte payload: the receiver owns it
            direct.send(request.type === "create" ? { ...request, genesis: request.genesis.slice(0) } : request);
            worker.send(request);
        }
        const fromDirect = direct.drain();
        expect(fromDirect.length).toBe(EXPECTED_REPLIES);
        const fromWorker = await collect(worker, EXPECTED_REPLIES);

        expect(fromWorker.map((r) => r.type)).toEqual(fromDirect.map((r) => r.type));
        const tickTables = (replies: Reply[]) => replies.filter((r): r is TableReply => r.type === "table" && r.answers === "tick");
        expect(tickTables(fromDirect).length).toBe(TICKS);
        expect(tickTables(fromWorker).length).toBe(TICKS);
        tickTables(fromDirect).forEach((t, i) => {
            const w = tickTables(fromWorker)[i]!;
            expect(w.bytes, `tick ${i}`).toBeInstanceOf(ArrayBuffer);
            expect(w.bytes.byteLength, `tick ${i}`).toBe(SLOTS * 64);
            expect(w.tick, `tick ${i}`).toBe(t.tick);
            expect(sameBytes(w.bytes, t.bytes), `tick ${i} table bytes`).toBe(true);
        });

        // every other reply agrees too: the table of a command, the status of a poison record, the scrub frames
        fromDirect.forEach((r, i) => {
            const w = fromWorker[i]!;
            expect(comparable(w), `reply ${i} (${r.type})`).toEqual(comparable(r));
            const [expected, got] = [bytesOf(r), bytesOf(w)];
            if (expected) expect(sameBytes(got!, expected), `reply ${i} (${r.type}) bytes`).toBe(true);
        });

        // the HUD was switched on part-way: the state_root rides the later replies, the same on both sides
        const roots = tickTables(fromWorker).map((t) => t.stateRootHex);
        expect(roots[0]).toBe("");
        expect(roots.at(-1)).toMatch(/^[0-9a-f]{64}$/);
        expect(roots).toEqual(tickTables(fromDirect).map((t) => t.stateRootHex));
    } finally {
        worker.close();
        direct.close();
    }
});

// @spec NC-ZOO-VIEW-015
test("the worker channel answers a fatal reply when the simulation cannot be created, and fatal to a request that follows", async () => {
    const worker = new WorkerChannel();
    try {
        worker.send({ type: "create", slotCount: 0, genesis: new ArrayBuffer(0) });
        worker.send({ type: "tick" });
        const replies = await collect(worker, 2);
        expect(replies.map((r) => r.type)).toEqual(["fatal", "fatal"]);
        expect((replies[0] as { message: string }).message).toMatch(/nz_create/);
    } finally {
        worker.close();
    }
});
