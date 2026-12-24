// SPIKE (untracked, report only): the Rust side of the GPU parity spike. Runs a scenario on the nc-zoo wasm module and
// streams Rust's tables to ./check.ts through a file or FIFO (see ./common.ts for the record format).
//   bun ./scripts/spike-gpu/ref.ts --scenario default --ticks 200 --mode onestep --to /path/fifo
// onestep: every TICK the module ingests (genesis included) becomes a pair (table before, table after).
// alone:   the table at the hand-off tick, then Rust's table after every one of the next --ticks ticks.
import { openSync, closeSync } from "node:fs";
import { Cmd, Ingest, RECORD_BYTES, Status, TICK_NS, ZooModule } from "../../src/sim/module";
import { hex, K_END, K_EXPECT, K_PAIR, K_START, merkleRoot, writeRecord } from "./common";

const arg = (name: string, fallback: string): string => {
    const i = process.argv.indexOf(`--${name}`);
    return i >= 0 && process.argv[i + 1] !== undefined ? process.argv[i + 1]! : fallback;
};
const SCENARIO = arg("scenario", "default");
const TICKS = Number(arg("ticks", "200"));
const MODE = arg("mode", "onestep");
const TO = arg("to", "");
const PLAYER = 1;
const STATIC_SLOTS = 64;
const CHECKPOINT_EVERY = 40n;
const typeOf = (t: Uint8Array, s: number) => t[s * 64 + 24]! | (t[s * 64 + 25]! << 8);

/** One host tick as SimServer.tick: a CHECKPOINT at positive multiples of 40, then the TICK. */
function hostTick(m: ZooModule): void {
    const t = m.currentTick();
    if (t > 0n && t % CHECKPOINT_EVERY === 0n) {
        m.encodeControl(Status.Checkpoint, m.epoch() + 1n, t * TICK_NS);
        if (m.ingest() !== Ingest.Checkpoint) throw new Error(`CHECKPOINT at ${t}`);
    }
    m.encodeControl(Status.Tick, t, t * TICK_NS);
    const code = m.ingest();
    if (code !== Ingest.Tick) throw new Error(`TICK ${t} returned ${code} (dlq reason ${m.lastDlqReason()})`);
    m.audioDrain(1024);
}

function spawn(m: ZooModule, slot: number, type: number, anim: number, p: [number, number, number], v: [number, number, number], health: number): void {
    m.encodeCommand(Cmd.Spawn, slot, slot, PLAYER, m.currentTick(), p[0], p[1], p[2], v[0], v[1], v[2], health, type, anim);
    const c = m.ingest();
    if (c !== Ingest.Applied) throw new Error(`spawn of slot ${slot} returned ${c} (dlq reason ${m.lastDlqReason()})`);
}

const WORDS = 16;
const snapI32 = (m: ZooModule) => new Int32Array(m.table().slice().buffer);

/**
 * A scenario: a Rust module brought to its start, plus a hook run before every TICK (commands of that tick).
 * `onTick(t, input, expected)` sees every one-step pair, the genesis ticks included.
 */
interface Scenario {
    slots: number;
    describe: string;
    /** feed the module up to the start tick; calls onPair for every TICK ingested on the way */
    prepare(m: ZooModule, onPair: (t: bigint, input: Uint8Array, expected: Uint8Array) => Promise<void>): Promise<void>;
    /** commands for tick t, before its TICK */
    before(m: ZooModule, t: bigint): void;
    /** alone mode: the tick whose table (after its commands) is handed to the GPU; undefined = right after prepare */
    handoff?: bigint;
}

/** Ingest a record stream; TICK records produce one-step pairs. */
async function ingestStream(m: ZooModule, bytes: Uint8Array, onPair: (t: bigint, i: Uint8Array, e: Uint8Array) => Promise<void>): Promise<void> {
    for (let at = 0; at < bytes.length; at += RECORD_BYTES) {
        const rec = bytes.subarray(at, at + RECORD_BYTES);
        const isTick = rec[22] === Status.Tick;
        const t = m.currentTick();
        const input = isTick ? m.table().slice() : undefined;
        m.record().set(rec);
        const code = m.ingest();
        if (isTick) {
            if (code !== Ingest.Tick) throw new Error(`stream TICK returned ${code}`);
            await onPair(t, input!, m.table().slice());
        }
        m.audioDrain(1024);
    }
}

function genesisScenario(seed: bigint, slots: number, boids: number, bugs: number, hunters: (m: ZooModule) => void, hunterTick: bigint): Scenario {
    return {
        slots,
        describe: `gen(seed ${seed}, slots ${slots}, boids ${boids}, bugs ${bugs}, genesis only)`,
        async prepare(m, onPair) {
            const g = m.gen(seed, slots, boids, bugs, 0n, 0n, true);
            if (g.length === 0) throw new Error("genesis does not fit");
            await ingestStream(m, g, onPair);
            if (m.dlqCount() !== 0n) throw new Error("genesis dead-lettered");
        },
        before(m, t) {
            if (t === hunterTick) hunters(m);
        },
        handoff: hunterTick,
    };
}

/** One hunter at the species-0 flock centroid (spike-chaos.ts's placement). */
function oneHunter(m: ZooModule): void {
    const st = m.flockStats(0);
    spawn(m, m.lowestDeadSlot(STATIC_SLOTS), 1, 0, [st.cx, st.cy, st.cz], [0, 0, 0], 1);
}

/** Three hunters on top of each of `k` evenly spaced alive boids: catches and deaths from the first tick. */
function hunterPack(k: number) {
    return (m: ZooModule): void => {
        const w = snapI32(m);
        const boids = m.slotsOfType(0);
        for (let h = 0; h < k; h++) {
            const s = boids[Math.floor(((h + 0.5) * boids.length) / k)]!;
            const p: [number, number, number] = [w[s * WORDS + 0]!, w[s * WORDS + 1]!, w[s * WORDS + 10]!];
            const v: [number, number, number] = [w[s * WORDS + 2]!, w[s * WORDS + 3]!, w[s * WORDS + 11]!];
            for (let r = 0; r < 3; r++) spawn(m, m.lowestDeadSlot(STATIC_SLOTS), 1, 0, [p[0] + r * 20_000, p[1], p[2]], v, 1);
        }
    };
}

/** The Z1 golden stream (seed 0x4E435A4F4F31, 4096 slots, 2048 boids, 256 bugs, 400 ticks): scripted commands, late
 * commands (rollback + replay), pulses, a poison record, hunter despawn/respawn. Every TICK is a one-step pair. */
function z1Scenario(): Scenario {
    return {
        slots: 4096,
        describe: "Z1 stream (fixtures/z1.json scenario): gen(0x4E435A4F4F31, 4096, 2048, 256, ticks 400, checkpoint 40)",
        async prepare(m, onPair) {
            const s = m.gen(0x4e435a4f4f31n, 4096, 2048, 256, 400n, 40n, false);
            await ingestStream(m, s, onPair);
        },
        before() {},
    };
}

/**
 * Dense fixture: every boid inside a ball of radius 0.6 CELL so each scan meets hundreds of candidates and the
 * 24-neighbour cap, the per-entity start and the visit order decide the sample; bugs packed the same way; 32 hunters
 * inside the ball (prey cap 64, catches); the 28 genesis-like trees replaced by 8 trees around the ball.
 */
function denseScenario(slots: number, boids: number, bugs: number, hunters: number): Scenario {
    return {
        slots,
        describe: `dense: ${boids} boids in a ball of radius 0.6 CELL at (0.5, -0.3, 11) CELL, ${bugs} bugs in a ball of 0.4 CELL, ${hunters} hunters in the ball, 8 trees, ${slots} slots`,
        async prepare(m, onPair) {
            let rng = 0x9e3779b97f4a7c15n;
            const next = () => {
                rng = (rng + 0x9e3779b97f4a7c15n) & 0xffffffffffffffffn;
                let z = rng;
                z = ((z ^ (z >> 30n)) * 0xbf58476d1ce4e5b9n) & 0xffffffffffffffffn;
                z = ((z ^ (z >> 27n)) * 0x94d049bb133111ebn) & 0xffffffffffffffffn;
                return z ^ (z >> 31n);
            };
            const uni = (r: number) => Number(next() % BigInt(2 * r + 1)) - r;
            const CELL = 1 << 20;
            const ball = (c: [number, number, number], r: number): [number, number, number] => {
                for (;;) {
                    const p: [number, number, number] = [uni(r), uni(r), uni(r)];
                    if (p[0] * p[0] + p[1] * p[1] + p[2] * p[2] <= r * r) return [c[0] + p[0], c[1] + p[1], c[2] + p[2]];
                }
            };
            const queue: (() => void)[] = [];
            for (let k = 0; k < 8; k++) {
                const a = (k * 2 * Math.PI) / 8;
                const x = Math.round(Math.cos(a) * 3.5 * CELL) + CELL / 2;
                const y = Math.round(Math.sin(a) * 3.5 * CELL);
                queue.push(() => spawn(m, k, 3, k & 3, [x, y, m.groundZ(x, y) + (1 << 21) + (1 << 21)], [0, 0, 0], 1));
            }
            const bc: [number, number, number] = [CELL / 2, -0.3 * CELL, 11 * CELL];
            let slot = STATIC_SLOTS;
            for (let k = 0; k < boids; k++) {
                const s = slot++;
                const p = ball(bc, Math.round(0.6 * CELL));
                const v: [number, number, number] = [uni(1500), uni(1500), uni(300)];
                const sp = Number(next() % 4n);
                queue.push(() => spawn(m, s, 0, sp, p, v, 3));
            }
            const gc: [number, number, number] = [-2 * CELL, 2 * CELL, 0];
            for (let k = 0; k < bugs; k++) {
                const s = slot++;
                const p = ball([gc[0], gc[1], m.groundZ(gc[0], gc[1]) + 3 * (1 << 19)], Math.round(0.4 * CELL));
                const v: [number, number, number] = [uni(500), uni(500), uni(100)];
                const sp = Number(next() % 4n);
                queue.push(() => spawn(m, s, 2, sp, p, v, 1));
            }
            for (let k = 0; k < hunters; k++) {
                const s = slot++;
                const p = ball(bc, Math.round(0.5 * CELL));
                queue.push(() => spawn(m, s, 1, 0, p, [uni(1200), uni(1200), 0], 1));
            }
            // 256 commands per tick bucket
            while (queue.length) {
                for (let k = 0; k < 256 && queue.length; k++) queue.shift()!();
                const t = m.currentTick();
                const input = m.table().slice();
                hostTick(m);
                await onPair(t, input, m.table().slice());
            }
        },
        before() {},
    };
}

function scenario(): Scenario {
    switch (SCENARIO) {
        case "default":
            return genesisScenario(7n, 8192, 4096, 512, oneHunter, 30n);
        case "kill":
            return genesisScenario(7n, 8192, 4096, 512, hunterPack(64), 30n);
        case "z1":
            return z1Scenario();
        case "dense":
            return denseScenario(8192, 4096, 512, 32);
        case "large":
            return genesisScenario(7n, 65536, 64959, 512, oneHunter, 300n);
        case "mid":
            return genesisScenario(7n, 32768, 16384, 512, oneHunter, 300n);
        default:
            throw new Error(`unknown scenario ${SCENARIO}`);
    }
}


const sc = scenario();
const m = await ZooModule.create(sc.slots);
const fd = openSync(TO, "w");
let pairs = 0;
const pair = async (t: bigint, input: Uint8Array, expected: Uint8Array) => {
    pairs++;
    writeRecord(fd, K_PAIR, t, input, expected);
};
const meta: Record<string, unknown> = { scenario: sc.describe, slots: sc.slots, mode: MODE };
if (MODE === "onestep") {
    await sc.prepare(m, pair);
    const start = m.currentTick();
    meta.first_tick_after_prepare = String(start);
    while (m.currentTick() < start + BigInt(TICKS)) {
        const t = m.currentTick();
        sc.before(m, t);
        const input = m.table().slice();
        hostTick(m);
        await pair(t, input, m.table().slice());
    }
    meta.pairs = pairs;
} else {
    await sc.prepare(m, async () => {});
    const handoff = sc.handoff ?? m.currentTick();
    while (m.currentTick() < handoff) {
        sc.before(m, m.currentTick());
        hostTick(m);
    }
    sc.before(m, handoff);
    const start = m.currentTick();
    writeRecord(fd, K_START, start, m.table().slice());
    for (let k = 0; k < TICKS; k++) {
        const t = m.currentTick();
        hostTick(m);
        writeRecord(fd, K_EXPECT, t, m.table().slice());
    }
    meta.start_tick = String(start);
    meta.rust_state_root = hex(m.stateRoot());
    meta.rust_state_root_recomputed = merkleRoot(m.table());
}
meta.last_tick = String(m.currentTick() - 1n);
meta.alive = { boids: m.alive(0), predators: m.alive(1), bugs: m.alive(2), trees: m.alive(3) };
meta.dlq = String(m.dlqCount());
const json = new TextEncoder().encode(JSON.stringify(meta));
writeRecord(fd, K_END, 0n, json);
closeSync(fd);
process.exit(0);
