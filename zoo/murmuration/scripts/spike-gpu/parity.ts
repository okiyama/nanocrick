// SPIKE (untracked, report only): byte parity of the WGSL tick (./tick.wgsl) against the Rust nc-zoo module.
//   bun ./scripts/spike-gpu/parity.ts --scenario default --ticks 200 --mode onestep
//   bun ./scripts/spike-gpu/parity.ts --scenario default --ticks 200 --mode alone
// onestep: for every TICK the Rust module ingests, the GPU takes Rust's table before that TICK and its output is
//          compared byte for byte with Rust's table after it, per stage (1 boids, 2a bugs, 2b predators, 3 whole tick).
// alone:   the GPU takes Rust's table once and then runs on its own outputs; every tick is compared with Rust's.
import { createHash } from "node:crypto";
import { writeFileSync } from "node:fs";
import { Cmd, Ingest, RECORD_BYTES, Status, TICK_NS, ZooModule } from "../../src/sim/module";
import { GpuTick, gpuDevice, MASK_ALL, MASK_BOIDS, MASK_BUGS, MASK_PREDATORS } from "./gpu-tick";

const arg = (name: string, fallback: string): string => {
    const i = process.argv.indexOf(`--${name}`);
    return i >= 0 && process.argv[i + 1] !== undefined ? process.argv[i + 1]! : fallback;
};
const SCENARIO = arg("scenario", "default");
const TICKS = Number(arg("ticks", "200"));
const MODE = arg("mode", "onestep");
const STAGES = arg("stages", "1,2a,2b,3").split(",");
const OUT = arg("out", "");
const PLAYER = 1;
const STATIC_SLOTS = 64;
const CHECKPOINT_EVERY = 40n;

export const FIELDS: [string, number, number][] = [
    ["pos_x_um", 0, 4],
    ["pos_y_um", 4, 4],
    ["vel_x_mm_s", 8, 4],
    ["vel_y_mm_s", 12, 4],
    ["rotation_mrad", 16, 4],
    ["health", 20, 4],
    ["entity_type", 24, 2],
    ["anim_state", 26, 2],
    ["state_flags", 28, 4],
    ["owner_player_id", 32, 4],
    ["last_ability_tick", 36, 4],
    ["pos_z_um", 40, 4],
    ["vel_z_mm_s", 44, 4],
    ["reserved", 48, 16],
];
const TYPE_NAMES = ["boid", "predator", "bug", "tree"];

function fieldValue(t: Uint8Array, slot: number, off: number, size: number): string {
    const dv = new DataView(t.buffer, t.byteOffset + slot * 64 + off, size);
    if (size === 4) return String(dv.getInt32(0, true));
    if (size === 2) return String(dv.getUint16(0, true));
    return Array.from(new Uint8Array(t.buffer, t.byteOffset + slot * 64 + off, size), (b) => b.toString(16).padStart(2, "0")).join("");
}
const typeOf = (t: Uint8Array, s: number) => t[s * 64 + 24]! | (t[s * 64 + 25]! << 8);
const aliveIn = (t: Uint8Array, s: number) => (t[s * 64 + 28]! & 1) !== 0;
const i32At = (t: Uint8Array, s: number, off: number) => new DataView(t.buffer, t.byteOffset + s * 64 + off, 4).getInt32(0, true);

export interface Mismatch {
    slot: number;
    type: string;
    field: string;
    gpu: string;
    rust: string;
    input: string;
}
interface StageResult {
    slots: number;
    bad: number;
    deferred: number;
    first?: Mismatch;
}

/**
 * Compare the slots selected by `types` (alive in the input, of those entity types; all slots when `types` is null).
 * In the per-type stages the catch of step 4 is not run, so a boid that Rust's step 4 touched (health changed or
 * HIT_FLASH set in Rust's output) is compared without its health and state_flags words ("deferred" to stage 3).
 */
export function compare(gpu: Uint8Array, rust: Uint8Array, input: Uint8Array, types: number[] | null): StageResult {
    const n = rust.length / 64;
    const r: StageResult = { slots: 0, bad: 0, deferred: 0 };
    for (let s = 0; s < n; s++) {
        if (types !== null && (!aliveIn(input, s) || !types.includes(typeOf(input, s)))) continue;
        r.slots++;
        let skip = (_: number) => false;
        if (types !== null && typeOf(input, s) === 0 && (i32At(rust, s, 20) !== i32At(input, s, 20) || (rust[s * 64 + 28]! & 4) !== 0)) {
            r.deferred++;
            skip = (b: number) => (b >= 20 && b < 24) || (b >= 28 && b < 32);
        }
        let badSlot = false;
        for (let b = 0; b < 64; b++) {
            if (skip(b)) continue;
            if (gpu[s * 64 + b] !== rust[s * 64 + b]) {
                badSlot = true;
                if (!r.first) {
                    const f = FIELDS.find(([, off, size]) => b >= off && b < off + size)!;
                    r.first = {
                        slot: s,
                        type: TYPE_NAMES[typeOf(input, s)] ?? String(typeOf(input, s)),
                        field: f[0],
                        gpu: fieldValue(gpu, s, f[1], f[2]),
                        rust: fieldValue(rust, s, f[1], f[2]),
                        input: fieldValue(input, s, f[1], f[2]),
                    };
                }
                break;
            }
        }
        if (badSlot) r.bad++;
    }
    return r;
}

export function merkleRoot(table: Uint8Array): string {
    const leaves: Buffer[] = [];
    for (let at = 0; at < table.length; at += 65536) {
        leaves.push(createHash("sha256").update(Buffer.from([0])).update(table.subarray(at, Math.min(at + 65536, table.length))).digest());
    }
    const h = createHash("sha256").update(Buffer.from([1]));
    for (const l of leaves) h.update(l);
    return h.digest("hex");
}
const hex = (b: Uint8Array) => Buffer.from(b).toString("hex");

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

// ---------------------------------------------------------------------------------------------------------------------
const sc = scenario();
const { adapterInfo } = await gpuDevice();
const gpu = await GpuTick.create(sc.slots);
const m = await ZooModule.create(sc.slots);
const STAGE_DEF: Record<string, { mask: number; types: number[] | null }> = {
    "1": { mask: MASK_BOIDS, types: [0] },
    "2a": { mask: MASK_BUGS, types: [2] },
    "2b": { mask: MASK_PREDATORS, types: [1] },
    "3": { mask: MASK_ALL, types: null },
};
const stats: Record<string, { ticks: number; full: number; slotTicks: number; badSlotTicks: number; deferred: number; first?: Mismatch & { tick: string } }> = {};
for (const s of STAGES) stats[s] = { ticks: 0, full: 0, slotTicks: 0, badSlotTicks: 0, deferred: 0 };
let pairs = 0;
let gpuMs = 0;
let catchesSeen = 0;
let deathsSeen = 0;
const t0 = performance.now();

async function onestep(t: bigint, input: Uint8Array, expected: Uint8Array): Promise<void> {
    pairs++;
    for (let s = 0; s < input.length / 64; s++) {
        if (aliveIn(input, s) && typeOf(input, s) === 0) {
            if ((expected[s * 64 + 28]! & 4) !== 0) catchesSeen++;
            if (!aliveIn(expected, s)) deathsSeen++;
        }
    }
    for (const st of STAGES) {
        const def = STAGE_DEF[st]!;
        gpu.cur = 0;
        gpu.upload(input);
        gpu.setClock(t, def.mask);
        const a = performance.now();
        await gpu.run(1);
        gpuMs += performance.now() - a;
        const out = await gpu.table();
        const r = compare(out, expected, input, def.types);
        const x = stats[st]!;
        x.ticks++;
        x.slotTicks += r.slots;
        x.badSlotTicks += r.bad;
        x.deferred += r.deferred;
        if (r.bad === 0) x.full++;
        if (r.first && !x.first) {
            x.first = { ...r.first, tick: String(t) };
            console.error(`stage ${st}: first mismatch at tick ${t}: ${JSON.stringify(r.first)} (${r.bad} slots)`);
        }
    }
}

const results: Record<string, unknown> = { scenario: sc.describe, adapter: adapterInfo, mode: MODE };
if (MODE === "onestep") {
    await sc.prepare(m, onestep);
    const start = m.currentTick();
    while (m.currentTick() < start + BigInt(TICKS)) {
        const t = m.currentTick();
        sc.before(m, t);
        const input = m.table().slice();
        hostTick(m);
        await onestep(t, input, m.table().slice());
    }
    results.pairs = pairs;
    results.first_tick_after_prepare = String(start);
    results.last_tick = String(m.currentTick() - 1n);
    results.boid_catch_events = catchesSeen;
    results.boid_deaths = deathsSeen;
    results.stages = stats;
} else {
    await sc.prepare(m, async () => {});
    // Rust alone up to the hand-off tick (its commands included), then the GPU runs on its own outputs
    const handoff = sc.handoff ?? m.currentTick();
    while (m.currentTick() < handoff) {
        sc.before(m, m.currentTick());
        hostTick(m);
    }
    sc.before(m, handoff);
    const start = m.currentTick();
    gpu.cur = 0;
    gpu.upload(m.table().slice());
    gpu.setClock(start, MASK_ALL);
    const series: { tick: string; bad: number; first?: Mismatch }[] = [];
    let firstBad: (Mismatch & { tick: string }) | undefined;
    let fullTicks = 0;
    for (let k = 0; k < TICKS; k++) {
        const t = m.currentTick();
        hostTick(m);
        const a = performance.now();
        await gpu.run(1);
        gpuMs += performance.now() - a;
        const out = await gpu.table();
        const expected = m.table().slice();
        const r = compare(out, expected, expected, null);
        if (r.bad === 0) fullTicks++;
        series.push({ tick: String(t), bad: r.bad, first: r.first });
        if (r.first && !firstBad) {
            firstBad = { ...r.first, tick: String(t) };
            console.error(`alone: first mismatch after tick ${t}: ${JSON.stringify(r.first)} (${r.bad} slots)`);
        }
    }
    const final = await gpu.table();
    results.start_tick = String(start);
    results.ticks = TICKS;
    results.full_parity_ticks = fullTicks;
    results.first_mismatch = firstBad ?? null;
    results.gpu_state_root = merkleRoot(final);
    results.rust_state_root = hex(m.stateRoot());
    results.rust_state_root_recomputed = merkleRoot(m.table());
    results.final_tables_equal = Buffer.compare(Buffer.from(final), Buffer.from(m.table())) === 0;
    results.alive = { boids: m.alive(0), predators: m.alive(1), bugs: m.alive(2), trees: m.alive(3) };
    results.bad_per_tick = series.filter((s) => s.bad > 0).slice(0, 10);
}
results.gpu_ms_total = Math.round(gpuMs);
results.wall_s = +((performance.now() - t0) / 1000).toFixed(1);
console.log(JSON.stringify(results, null, 1));
if (OUT) writeFileSync(OUT, JSON.stringify(results));
process.exit(0);
