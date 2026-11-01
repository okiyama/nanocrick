import { afterEach, describe, expect, test } from "bun:test";
import { createApp, type App } from "@dylanebert/shallot";
import { MurmurationClockPlugin } from "../src/plugin/clock";
import { type ClockModule, ZooHost } from "../src/plugin/host";
import { RECORD_BYTES } from "../src/sim/module";
import { STATUS, TICK_NS } from "./helpers";

interface Seen {
    status: number;
    sequenceId: bigint;
    timestampNs: bigint;
    fixedTick: number;
}

/**
 * In-memory stand-in for the subset of ZooModule the clock uses. It plays the encoder (fills the
 * staging record: sequence_id at 0..7, timestamp_ns at 8..15, status_flag at 22), plays the clock
 * gate of NC-ZOO-IN-003, records every ingested record, and notes any rule violation.
 */
function fakeModule(fixedTick: () => number) {
    const staging = new Uint8Array(RECORD_BYTES);
    const view = new DataView(staging.buffer);
    let tick = 0n;
    let epoch = 0n;
    const seen: Seen[] = [];
    const raw: Uint8Array[] = [];
    const violations: string[] = [];
    const module: ClockModule = {
        currentTick: () => tick,
        epoch: () => epoch,
        record: () => staging,
        encodeControl(status, sequenceId, timestampNs) {
            staging.fill(0);
            view.setBigUint64(0, sequenceId, true);
            view.setBigUint64(8, timestampNs, true);
            staging[22] = status;
        },
        ingest() {
            const status = staging[22]!;
            const sequenceId = view.getBigUint64(0, true);
            const timestampNs = view.getBigUint64(8, true);
            seen.push({ status, sequenceId, timestampNs, fixedTick: fixedTick() });
            raw.push(staging.slice());
            if (status === STATUS.TICK) {
                if (sequenceId !== tick) violations.push(`TICK ${sequenceId} at current_tick ${tick}`);
                if (timestampNs !== sequenceId * TICK_NS) violations.push(`TICK ${sequenceId} timestamp ${timestampNs}`);
                tick += 1n;
                return 3;
            }
            if (status === STATUS.CHECKPOINT) {
                if (sequenceId !== epoch + 1n) violations.push(`CHECKPOINT ${sequenceId} after epoch ${epoch}`);
                if (timestampNs !== tick * TICK_NS) violations.push(`CHECKPOINT timestamp ${timestampNs} at tick ${tick}`);
                epoch = sequenceId;
                return 4;
            }
            violations.push(`unexpected status 0x${status.toString(16)}`);
            return 2;
        },
    };
    return { module, seen, raw, violations };
}

let app: App | undefined;
afterEach(() => {
    app?.dispose();
    app = undefined;
});

async function setup() {
    app = await createApp({ defaults: false, plugins: [MurmurationClockPlugin] });
    const world = app.world;
    const fake = fakeModule(() => world.time.fixedTick);
    world.resource(ZooHost).module = fake.module;
    return { world, ...fake };
}

const label = (r: Seen) => `${r.status === STATUS.TICK ? "TICK" : r.status === STATUS.CHECKPOINT ? "CHECKPOINT" : "?"} ${r.sequenceId}`;

describe("Murmuration/Clock", () => {
    // @spec NC-ZOO-VIEW-001
    test("a TICK on every third fixed tick, counting from sequence 0, and nothing in between", async () => {
        const { world, seen, violations } = await setup();
        for (let i = 0; i < 120; i++) world.tick();
        expect(seen.map(label)).toEqual(Array.from({ length: 40 }, (_, k) => `TICK ${k}`));
        for (const r of seen) expect(r.fixedTick % 3).toBe(0);
        expect(violations).toEqual([]);
        world.step(0); // no fixed tick completes: no ingest
        expect(seen.length).toBe(40);
    });

    // @spec NC-ZOO-VIEW-001
    test("a CHECKPOINT for the next epoch immediately before each TICK whose sequence_id is a positive multiple of 40", async () => {
        const { world, seen, violations } = await setup();
        for (let i = 0; i < 123; i++) world.tick();
        const expected = [
            ...Array.from({ length: 40 }, (_, k) => `TICK ${k}`),
            "CHECKPOINT 1",
            "TICK 40",
        ];
        expect(seen.map(label)).toEqual(expected);
        // the CHECKPOINT and the TICK it precedes are ingested by the same fixed tick
        expect(seen[40]!.fixedTick).toBe(seen[41]!.fixedTick);
        expect(seen[40]!.timestampNs).toBe(40n * TICK_NS);

        for (let i = 123; i < 243; i++) world.tick();
        const second = seen.map(label).filter((l) => l.startsWith("CHECKPOINT"));
        expect(second).toEqual(["CHECKPOINT 1", "CHECKPOINT 2"]);
        expect(seen.map(label).slice(-2)).toEqual(["CHECKPOINT 2", "TICK 80"]);
        expect(violations).toEqual([]);
    });

    // @spec NC-ZOO-VIEW-001
    test("ingests no record other than TICK and CHECKPOINT", async () => {
        const { world, seen } = await setup();
        for (let i = 0; i < 250; i++) world.tick();
        for (const r of seen) expect(new Set<number>([STATUS.TICK, STATUS.CHECKPOINT]).has(r.status)).toBe(true);
    });

    // @spec NC-ZOO-VIEW-003
    test("every ingested record is appended to the ingress log in ingress order", async () => {
        const { world, raw } = await setup();
        for (let i = 0; i < 123; i++) world.tick();
        const log = world.resource(ZooHost).ingressLog;
        expect(log.length).toBe(raw.length);
        expect(log.bytes()).toEqual(Uint8Array.from(raw.flatMap((r) => [...r])));
    });
});
