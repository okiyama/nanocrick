import { afterEach, describe, expect, test } from "bun:test";
import { ENTITY_WORDS } from "../src/sim/layout";
import { Cmd, Ingest, PureModule, Status, TICK_NS, ZOO_EXPORT_NAMES, ZooModule } from "../src/sim/module";
import { bytesAt, exportsOf } from "./helpers";

// Fork instances (zoo-design.md §5 "Forks") through the module wrappers: createFork, fork, entityPos and diffCount over
// nz_create_fork, nz_fork, nz_entity_pos and nz_diff_count (NC-ZOO-SIM-032 to 035; the live-instance clauses of NC-ZOO-ABI-003 to 005).

const SLOTS = 1024;
const BOIDS = 600;
const BUGS = 60;
/** The first slot after the harrier of the generated park: dead after the genesis. */
const SPARE = 64 + BOIDS + BUGS + 1;
const BOID = 0;
const PREDATOR = 1;
const BUG = 2;
const W_UM = 16_777_216;
const DEAD_LETTERED = Ingest.DeadLettered;

const made: ZooModule[] = [];
afterEach(() => {
    for (const m of made.splice(0)) m.destroy();
});
function track(m: ZooModule): ZooModule {
    made.push(m);
    return m;
}

// ---- reading slot tables --------------------------------------------------------------------------------------------

type Field = keyof typeof ENTITY_WORDS;
/** A word of a slot (the table must start at an aligned offset: pass copies). */
function word(table: Uint8Array, slot: number, field: Field): number {
    return new Int32Array(table.buffer, table.byteOffset, table.byteLength / 4)[slot * 16 + ENTITY_WORDS[field]]!;
}
function setWord(table: Uint8Array, slot: number, field: Field, value: number): void {
    new Int32Array(table.buffer, table.byteOffset, table.byteLength / 4)[slot * 16 + ENTITY_WORDS[field]] = value;
}
const isAlive = (table: Uint8Array, slot: number) => (word(table, slot, "state_flags") & 1) === 1;
const entityType = (table: Uint8Array, slot: number) => word(table, slot, "type_anim") & 0xffff;
const isAliveBoid = (table: Uint8Array, slot: number) => isAlive(table, slot) && entityType(table, slot) === BOID;
const position = (table: Uint8Array, slot: number): [number, number, number] => [
    word(table, slot, "pos_x_um"),
    word(table, slot, "pos_y_um"),
    word(table, slot, "pos_z_um"),
];
const sameBytes = (a: Uint8Array, b: Uint8Array) => Buffer.compare(a, b) === 0;

// ---- driving instances --------------------------------------------------------------------------------------------

async function genesis(): Promise<Uint8Array> {
    return new PureModule(await exportsOf()).gen(0x464f524bn, SLOTS, BOIDS, BUGS, 0n, 0n, true);
}

/** A live instance after the generator's genesis: three ticks, no barrier. */
async function liveModule(): Promise<ZooModule> {
    const m = track(await ZooModule.create(SLOTS));
    const g = await genesis();
    for (let at = 0; at < g.length; at += 128) {
        m.record().set(g.subarray(at, at + 128));
        expect([Ingest.Applied, Ingest.Tick] as number[]).toContain(m.ingest());
    }
    expect(m.currentTick()).toBe(3n);
    return m;
}

async function forkModule(slots = SLOTS): Promise<ZooModule> {
    return track(await ZooModule.createFork(slots));
}

function tick(m: ZooModule, n = 1): void {
    for (let i = 0; i < n; i++) {
        const t = m.currentTick();
        m.encodeControl(Status.Tick, t, t * TICK_NS);
        expect(m.ingest()).toBe(Ingest.Tick);
    }
}

interface Command {
    kind: number;
    domain: number;
    target: number;
    tick: bigint;
    pos?: [number, number, number];
    vel?: [number, number, number];
    amount?: number;
    type?: number;
    anim?: number;
}
function send(m: ZooModule, c: Command): number {
    const [x, y, z] = c.pos ?? [0, 0, 0];
    const [vx, vy, vz] = c.vel ?? [0, 0, 0];
    m.encodeCommand(c.kind, c.domain, c.target, 1, c.tick, x, y, z, vx, vy, vz, c.amount ?? 0, c.type ?? 0, c.anim ?? 0);
    return m.ingest();
}
const hunter = (slot: number, tick: bigint, pos: [number, number, number]): Command => ({
    kind: Cmd.Spawn,
    domain: slot,
    target: slot,
    tick,
    pos,
    vel: [1200, 0, 0],
    amount: 1,
    type: PREDATOR,
    anim: 0,
});
const pulse = (boid: number, tick: bigint): Command => ({ kind: Cmd.Ability, domain: boid, target: boid, tick });

// ---- the exports ------------------------------------------------------------------------------------------------

describe("the fork exports", () => {
    // @spec NC-ZOO-ABI-001, NC-ZOO-SIM-032, NC-ZOO-SIM-035
    test("ZOO_EXPORT_NAMES lists nz_create_fork, nz_fork, nz_entity_pos and nz_diff_count", () => {
        for (const name of ["nz_create_fork", "nz_fork", "nz_entity_pos", "nz_diff_count"]) expect(ZOO_EXPORT_NAMES).toContain(name as never);
    });

    // @spec NC-ZOO-SIM-032, NC-ZOO-SIM-035
    test("the module exports the four functions with the arities of the design table", async () => {
        const ex = (await exportsOf()) as unknown as Record<string, Function>;
        expect([ex.nz_create_fork?.length, ex.nz_fork?.length, ex.nz_entity_pos?.length, ex.nz_diff_count?.length]).toEqual([1, 4, 3, 4]);
    });
});

describe("ZooModule.createFork", () => {
    // @spec NC-ZOO-SIM-032, NC-ZOO-SIM-017
    test("builds a fork instance: a table of zeros, the clock at 0, no ring slot for any tick and no committed image", async () => {
        const f = await forkModule(256);
        expect(f.handle).not.toBe(0);
        expect(f.slotCount).toBe(256);
        const table = f.table();
        expect(table.length).toBe(256 * 64);
        expect(table.every((b) => b === 0)).toBe(true);
        expect([f.currentTick(), f.epoch(), f.dlqCount(), f.audioDropped()]).toEqual([0n, 0n, 0n, 0n]);
        expect([f.ringSlot(0n), f.ringSlot(1n), f.ringSlot(1n << 40n)]).toEqual([undefined, undefined, undefined]);
        expect(f.imageLen()).toBe(0);
        const live = track(await ZooModule.create(256));
        expect(live.ringSlot(0n)).toBeDefined();
        expect(sameBytes(f.stateRoot(), live.stateRoot())).toBe(true);
    });

    // @spec NC-ZOO-SIM-032
    test("refuses a slot count outside 1..=65536 as create does, naming nz_create_fork", async () => {
        for (const n of [0, 65_537]) {
            await expect(ZooModule.createFork(n)).rejects.toThrow(`nz_create_fork(${n}) returned 0`);
            await expect(ZooModule.create(n)).rejects.toThrow(`nz_create(${n}) returned 0`);
        }
    });

    // @spec NC-ZOO-SIM-032
    test("fromExportsFork is nz_create_fork on loaded exports: a module for a slot count the simulation accepts, undefined for one it refuses", async () => {
        const ex = await exportsOf();
        expect(ZooModule.fromExportsFork(ex, 0)).toBeUndefined();
        expect(ZooModule.fromExportsFork(ex, 65_537)).toBeUndefined();
        const f = ZooModule.fromExportsFork(ex, 128);
        expect(f).toBeInstanceOf(ZooModule);
        track(f!);
        expect(f!.slotCount).toBe(128);
        expect(f!.ringSlot(0n)).toBeUndefined();
    });

    // @spec NC-ZOO-SIM-032
    test("recreate of a fork instance builds a fork instance", async () => {
        const f = await forkModule(128);
        const again = track(f.recreate());
        expect(again.slotCount).toBe(128);
        expect(again.ringSlot(0n)).toBeUndefined();
    });
});

// ---- nz_fork ------------------------------------------------------------------------------------------------------

describe("ZooModule.fork", () => {
    // @spec NC-ZOO-SIM-032
    test("loads a verbatim table and a tick: 0, the table, the clock at the tick and every counter at 0", async () => {
        const live = await liveModule();
        tick(live, 4);
        const table = live.table().slice();
        const f = await forkModule();
        expect(f.fork(table, 9n)).toBe(0);
        expect(sameBytes(f.table(), table)).toBe(true);
        expect(f.currentTick()).toBe(9n);
        expect(f.windowLow()).toBe(9n);
        expect([f.epoch(), f.dlqCount(), f.lastDlqReason(), f.audioDropped()]).toEqual([0n, 0n, 0, 0n]);
        expect(f.audioDrain(16)).toEqual([]);
        expect(sameBytes(f.stateRoot(), live.stateRoot())).toBe(true);
        expect(f.ringSlot(9n)).toBeUndefined();
    });

    // @spec NC-ZOO-SIM-032
    test("may be repeated after any records, an END_OF_STREAM included, and leaves the staging record untouched", async () => {
        const live = await liveModule();
        const table = live.table().slice();
        const f = await forkModule();
        expect(f.fork(table, 3n)).toBe(0);
        send(f, hunter(SPARE, 3n, [0, 0, 11 << 20]));
        tick(f, 2);
        f.encodePoison();
        expect(f.ingest()).toBe(Ingest.DeadLettered);
        f.encodeControl(Status.EndOfStream, 0n, 0n);
        expect(f.ingest()).toBe(Ingest.EndOfStream);
        f.encodeControl(Status.Tick, 5n, 5n * TICK_NS);
        expect(f.ingest()).toBe(Ingest.Stopped);
        // the staging record now holds that TICK; a load changes the instance, not the record
        const staged = f.record().slice();
        expect(f.fork(table, 3n)).toBe(0);
        expect(sameBytes(f.record(), staged)).toBe(true);
        expect(sameBytes(f.table(), table)).toBe(true);
        expect([f.currentTick(), f.dlqCount(), f.lastDlqReason()]).toEqual([3n, 0n, 0]);
        tick(f); // running again: the stopped state is cleared
        expect(f.currentTick()).toBe(4n);
    });

    // @spec NC-ZOO-SIM-032
    test("returns 2 for a wrong length, 4 for a slot out of bounds and 2 on a live instance, changing nothing", async () => {
        const live = await liveModule();
        tick(live, 2);
        const table = live.table().slice();
        const f = await forkModule();
        expect(f.fork(table, 5n)).toBe(0);
        tick(f, 3);
        const [before, tickBefore] = [f.table().slice(), f.currentTick()];
        const unchanged = () => {
            expect(sameBytes(f.table(), before)).toBe(true);
            expect(f.currentTick()).toBe(tickBefore);
        };
        for (const bad of [new Uint8Array(0), table.slice(0, table.length - 1), table.slice(0, table.length - 64), new Uint8Array(table.length + 64)]) {
            expect(f.fork(bad, 99n)).toBe(2);
            unchanged();
        }
        for (const [slot, field, value] of [
            [65, "pos_x_um", W_UM + 1],
            [65, "pos_z_um", -1],
            [65, "vel_y_mm_s", 7201],
            [65, "health", 0],
            [3, "pos_y_um", -W_UM - 1],
            [3, "vel_x_mm_s", -7201],
        ] as const) {
            const bad = table.slice();
            setWord(bad, slot, field, value);
            expect(f.fork(bad, 99n), `${field} of slot ${slot}`).toBe(4);
            unchanged();
        }
        // a live instance refuses a well-formed table
        const [liveTable, liveTick] = [live.table().slice(), live.currentTick()];
        expect(live.fork(table, 1n)).toBe(2);
        expect(sameBytes(live.table(), liveTable)).toBe(true);
        expect(live.currentTick()).toBe(liveTick);
        expect(live.ringSlot(liveTick)).toBeDefined();
    });
});

// ---- the gate, CHECKPOINT and nz_restore on a fork -----------------------------------------------------------------

describe("a fork instance's records", () => {
    // @spec NC-ZOO-SIM-033, NC-ZOO-ABI-003, NC-ZOO-ABI-004
    test("a past-tick command is dead-lettered with reason 11, a CHECKPOINT with reason 10, no image is committed and nz_restore returns 2", async () => {
        const live = await liveModule();
        tick(live, 3);
        live.encodeControl(Status.Checkpoint, 1n, live.currentTick() * TICK_NS);
        expect(live.ingest()).toBe(Ingest.Checkpoint); // the live instance commits the record a fork refuses
        const image = live.image();
        expect(image.length).toBeGreaterThan(0);
        const f = await forkModule();
        expect(f.fork(live.table().slice(), live.currentTick())).toBe(0);
        tick(f, 2);
        const t = f.currentTick();
        const rot = (at: bigint): Command => ({ kind: Cmd.SetRotation, domain: 65, target: 65, tick: at, amount: 5 });
        expect(send(f, rot(t - 1n))).toBe(DEAD_LETTERED);
        expect(f.lastDlqReason()).toBe(11);
        expect(send(f, rot(t + 1n))).toBe(DEAD_LETTERED);
        expect(send(f, rot(t))).toBe(Ingest.Applied);
        f.encodeControl(Status.Checkpoint, 1n, t * TICK_NS);
        expect(f.ingest()).toBe(Ingest.DeadLettered);
        expect(f.lastDlqReason()).toBe(10);
        expect([f.epoch(), f.imageLen(), f.dlqCount()]).toEqual([0n, 0, 3n]);
        // nz_restore: 2 and nothing changes, for a valid image and for garbage
        const [table, clock] = [f.table().slice(), f.currentTick()];
        expect(f.restore(image)).toBe(2);
        expect(f.restore(new Uint8Array(8192).fill(0xab))).toBe(2);
        expect(sameBytes(f.table(), table)).toBe(true);
        expect([f.currentTick(), f.epoch(), f.imageLen()]).toEqual([clock, 0n, 0]);
        // a live instance restores the same image (control)
        const other = track(await ZooModule.create(SLOTS));
        expect(other.restore(image)).toBe(0);
    });
});

// ---- nz_entity_pos and nz_diff_count --------------------------------------------------------------------------------

describe("ZooModule.entityPos", () => {
    // @spec NC-ZOO-SIM-035
    test("reads the three position fields of any slot, alive or not, and zeros beyond the table", async () => {
        const live = await liveModule();
        tick(live, 5);
        const table = live.table().slice();
        const f = await forkModule();
        expect(f.fork(table, live.currentTick())).toBe(0);
        for (const m of [live, f]) {
            for (let slot = 0; slot < SLOTS; slot++) {
                expect(m.entityPos(slot)).toEqual({ pos: position(table, slot), alive: isAlive(table, slot) });
            }
            for (const slot of [SLOTS, SLOTS + 1, 1 << 20, 0xffff_ffff]) expect(m.entityPos(slot), `slot ${slot}`).toEqual({ pos: [0, 0, 0], alive: false });
        }
        // the dead keep their position
        expect(f.entityPos(SPARE)).toEqual({ pos: [0, 0, 0], alive: false });
        expect(send(f, { kind: Cmd.Despawn, domain: 70, target: 70, tick: f.currentTick() })).toBe(Ingest.Applied);
        expect(f.entityPos(70)).toEqual({ pos: position(table, 70), alive: false });
        expect(position(table, 70)).not.toEqual([0, 0, 0]);
    });
});

describe("ZooModule.diffCount", () => {
    // @spec NC-ZOO-SIM-035
    test("counts the alive boids that moved by more than the threshold or are not alive boids in the given table", async () => {
        const live = await liveModule();
        tick(live, 5);
        const base = live.table().slice();
        const f = await forkModule();
        expect(f.fork(base, live.currentTick())).toBe(0);
        expect(isAliveBoid(base, 100) && isAliveBoid(base, 101) && isAliveBoid(base, 102)).toBe(true);
        expect(f.alive(BOID)).toBe(BOIDS);
        const moved = (edit: (t: Uint8Array) => void) => {
            const t = base.slice();
            edit(t);
            return t;
        };
        expect(f.diffCount(base, 10_000)).toBe(0);
        for (const field of ["pos_x_um", "pos_y_um", "pos_z_um"] as const) {
            const by = (d: number) => moved((t) => setWord(t, 100, field, word(t, 100, field) + d));
            expect(f.diffCount(by(11_000), 10_000), `${field} +11 mm`).toBe(1);
            expect(f.diffCount(by(-11_000), 10_000), `${field} -11 mm`).toBe(1);
            expect(f.diffCount(by(9_000), 10_000), `${field} +9 mm`).toBe(0);
            expect(f.diffCount(by(10_000), 10_000), `${field} exactly the threshold`).toBe(0);
            expect(f.diffCount(by(10_001), 10_000), `${field} one micrometre over`).toBe(1);
        }
        // not an alive boid in the given table: dead, a bug, empty
        expect(f.diffCount(moved((t) => setWord(t, 101, "state_flags", 0)), 10_000)).toBe(1);
        expect(f.diffCount(moved((t) => setWord(t, 101, "type_anim", BUG)), 10_000)).toBe(1);
        expect(f.diffCount(moved((t) => t.fill(0, 102 * 64, 103 * 64)), 10_000)).toBe(1);
        // not an alive boid here: never counted (the harrier, an empty slot)
        expect(f.diffCount(moved((t) => setWord(t, 64 + BOIDS + BUGS, "pos_x_um", 0)), 10_000)).toBe(0);
        expect(f.diffCount(moved((t) => setWord(t, SPARE, "pos_x_um", 5_000_000)), 10_000)).toBe(0);
        // a negative threshold counts every alive boid of this table; a large one only the slots that are no longer alive boids
        expect(f.diffCount(base, -1)).toBe(BOIDS);
        expect(f.diffCount(base, -(2 ** 31))).toBe(BOIDS);
        expect(f.diffCount(moved((t) => setWord(t, 100, "state_flags", 0)), 2 ** 31 - 1)).toBe(1);
        expect(f.diffCount(base, 2 ** 31 - 1)).toBe(0);
    });

    // @spec NC-ZOO-SIM-035
    test("is 0xFFFFFFFF for a table of the wrong length, from the raw export as an i32 and from the wrapper as a number", async () => {
        const live = await liveModule();
        const base = live.table().slice();
        const ex = await exportsOf();
        const f = track(ZooModule.fromExportsFork(ex, SLOTS)!); // on the shared exports, so that the raw export below sees its handle
        expect(f.fork(base, 3n)).toBe(0);
        for (const bad of [new Uint8Array(0), base.slice(0, base.length - 1), base.slice(0, base.length - 64), new Uint8Array(base.length + 64)]) {
            expect(f.diffCount(bad, 10_000)).toBe(0xffff_ffff);
        }
        const ptr = ex.nz_alloc(base.length);
        try {
            bytesAt(ex, ptr, base.length).set(base);
            expect(ex.nz_diff_count(f.handle, ptr, base.length, 10_000)).toBe(0);
            expect(ex.nz_diff_count(f.handle, ptr, base.length - 64, 10_000) >>> 0).toBe(0xffff_ffff);
        } finally {
            ex.nz_free(ptr, base.length);
        }
    });
});

// ---- the fork invariant through the module --------------------------------------------------------------------------

describe("the fork invariant", () => {
    const F = 70;
    // @spec NC-ZOO-SIM-034
    test.each([0, 1, 39, 63])("a fork given a hunter and a pulse reaches the live instance that takes them d = %d ticks late", async (d) => {
        const a = await liveModule();
        // a hunter already in the park, then the live instance runs to tick t with no barrier
        expect(send(a, hunter(SPARE, 3n, [3 << 20, -(2 << 20), 11 << 20]))).toBe(Ingest.Applied);
        tick(a, 22);
        const t = a.currentTick();
        expect(a.epoch()).toBe(0n); // no barrier
        const atT = a.table().slice();
        tick(a, d);
        const late = a.table().slice();

        // C: a hunter into the lowest slot >= 64 dead at t, a pulse on the boid nearest the flock's centroid alive at t and at the late ingest
        const flock = Array.from({ length: SLOTS }, (_, k) => k).filter((k) => k >= 64 && isAliveBoid(atT, k));
        const sum = flock.reduce((s, k) => position(atT, k).map((v, i) => s[i]! + v), [0, 0, 0]);
        const centre = sum.map((v) => Math.trunc(v / flock.length)) as [number, number, number];
        const distance = (k: number) => position(atT, k).reduce((s, v, i) => s + (v - centre[i]!) ** 2, 0);
        const both = flock.filter((k) => isAliveBoid(late, k));
        const nearest = both.reduce((best, k) => (distance(k) < distance(best) ? k : best));
        const dead = Array.from({ length: SLOTS - 64 }, (_, k) => k + 64).find((k) => !isAlive(atT, k))!;
        const commands = [hunter(dead, t, centre), pulse(nearest, t)];

        // B: loaded from A's table at t, takes C on time, runs F ticks; its table after d ticks is checked on the way
        const b = await forkModule();
        expect(b.fork(atT, t)).toBe(0);
        for (const c of commands) expect(send(b, c)).toBe(Ingest.Applied);
        tick(b, d);
        const middle = b.table().slice();
        tick(b, F - d);

        // A takes C d ticks late: rollback and replay when d > 0
        for (const c of commands) expect(send(a, c)).toBe(d === 0 ? Ingest.Applied : Ingest.Replayed);
        expect(a.currentTick()).toBe(t + BigInt(d));
        expect(sameBytes(a.table(), middle)).toBe(true);
        tick(a, F - d);
        expect(a.currentTick()).toBe(b.currentTick());
        expect(sameBytes(a.table(), b.table())).toBe(true);
        expect(sameBytes(a.stateRoot(), b.stateRoot())).toBe(true);
        // C mattered: the same fork without it ends elsewhere
        const control = await forkModule();
        expect(control.fork(atT, t)).toBe(0);
        tick(control, F);
        expect(sameBytes(control.table(), b.table())).toBe(false);
        expect(b.diffCount(control.table().slice(), 10_000)).toBeGreaterThan(20);
    });
});

// ---- memory ---------------------------------------------------------------------------------------------------------

describe("a fork instance's memory", () => {
    // @spec NC-ZOO-SIM-032, NC-ZOO-SIM-013
    test("after nz_create_fork, loading a table, ingesting records, the state root, nz_entity_pos and nz_diff_count do not grow the module's memory", async () => {
        const ex = await exportsOf();
        const live = await liveModule();
        const table = live.table().slice();
        const h = ex.nz_create_fork(SLOTS);
        expect(h).not.toBe(0);
        try {
            const ptr = ex.nz_alloc(table.length);
            const out = ex.nz_alloc(1024); // outputs: a state root, a digest, a position, 4 DLQ records (512 bytes), 4 audio events
            bytesAt(ex, ptr, table.length).set(table);
            const baseline = ex.memory.buffer.byteLength;
            for (let round = 0; round < 3; round++) {
                expect(ex.nz_fork(h, ptr, table.length, 3n)).toBe(0);
                for (let t = 3n; t < 8n; t++) {
                    ex.nz_encode_control(h, Status.Tick, t, t * TICK_NS);
                    expect(ex.nz_ingest(h)).toBe(Ingest.Tick);
                }
                ex.nz_encode_poison(h);
                expect(ex.nz_ingest(h)).toBe(Ingest.DeadLettered);
                ex.nz_encode_control(h, Status.Checkpoint, 1n, 8n * TICK_NS);
                expect(ex.nz_ingest(h)).toBe(Ingest.DeadLettered);
                ex.nz_state_root(h, out);
                ex.nz_dlq_digest(h, out);
                ex.nz_entity_pos(h, 70, out);
                expect(ex.nz_diff_count(h, ptr, table.length, 10_000)).toBeGreaterThan(0);
                ex.nz_dlq_copy(h, out, 4);
                ex.nz_audio_drain(h, out, 4);
            }
            expect(ex.memory.buffer.byteLength).toBe(baseline);
        } finally {
            ex.nz_destroy(h);
        }
    });
});
