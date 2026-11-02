import { describe, expect, test } from "bun:test";
import type { FatalReply, ScrubFrameReply, FileReply } from "../src/host/protocol";
import { Cmd, Status, TICK_NS } from "../src/sim/module";
import { genesisBytes } from "./helpers";
import { AIR, boot, hex, logged, only, SLOTS, smallGenesis, statuses, tables } from "./server";

const RECORD = 128;
const GENESIS_RECORDS = genesisBytes().length / RECORD;

describe("create", () => {
    // @spec NC-ZOO-VIEW-014, NC-ZOO-VIEW-015
    test("ingests the genesis in order into the log and answers with the first table: tick, bytes, counts, no state_root while the HUD is hidden", async () => {
        const { server, created } = await boot();
        const [t] = tables(created);
        expect(created.length).toBe(1);
        expect(t).toBeDefined();
        expect(t!.answers).toBe("create");
        expect(t!.slotCount).toBe(SLOTS);
        expect(t!.bytes.byteLength).toBe(SLOTS * 64);
        expect(t!.tick).toBe(server.module!.currentTick());
        expect(t!.tick).toBeGreaterThan(0n); // the batched genesis ends with TICK G - 1
        expect(t!.epoch).toBe(0n);
        expect([...t!.alive]).toEqual([0, 1, 2, 3].map((type) => server.module!.alive(type)));
        expect(t!.alive[0]).toBeGreaterThan(0);
        expect(t!.alive[3]).toBeGreaterThan(0);
        expect(t!.dlqCount).toBe(0n);
        expect(t!.lastDlqReason).toBe(0);
        expect([t!.windowLow, t!.windowHigh]).toEqual([server.module!.windowLow(), server.module!.currentTick()]);
        expect(t!.audioDropped).toBe(0n);
        expect(t!.logBase).toBe(0);
        expect(t!.tickMs).toBe(0);
        expect(t!.verifyLine).toBe("");
        expect(t!.stateRootHex).toBe("");
        expect(t!.imageAvailable).toBe(false);
        // the log is exactly the genesis file
        expect(server.ingressLog.length).toBe(GENESIS_RECORDS);
        expect(server.ingressLog.bytes()).toEqual(genesisBytes());
    });

    // @spec NC-ZOO-VIEW-009, NC-ZOO-VIEW-014
    test("drains the genesis' audio: the resident sounds are not new sounds", async () => {
        const { server, created } = await boot();
        expect(tables(created)[0]!.audio).toEqual([]);
        expect(server.module!.audioDrain(1024)).toEqual([]);
    });

    // @spec NC-ZOO-VIEW-015
    test("carries five flock statistics (species 0..3 and all birds) and the alive counts per type 0, 1, 2, 3", async () => {
        const { server, created } = await boot();
        const [t] = tables(created);
        expect(t!.stats.length).toBe(5);
        const all = server.module!.flockStats(4);
        expect(all.n).toBeGreaterThan(0);
        expect(t!.stats[4]).toEqual(all);
        for (const species of [0, 1, 2, 3]) expect(t!.stats[species]).toEqual(server.module!.flockStats(species));
        expect(t!.stats.slice(0, 4).reduce((sum, s) => sum + s.n, 0)).toBe(all.n);
        expect(t!.alive.length).toBe(4);
    });

    // @spec NC-ZOO-VIEW-015
    test("fatal: nz_create returning 0 (a slot_count outside 1..=65536) is answered by a fatal reply with a message", async () => {
        for (const slotCount of [0, 65_537]) {
            const { created } = await boot({ slots: slotCount });
            expect(created.length, `slot_count ${slotCount}`).toBe(1);
            const fatal = created[0] as FatalReply;
            expect(fatal.type).toBe("fatal");
            expect(fatal.message).toMatch(/nz_create/);
            expect(fatal.message).toContain(String(slotCount));
        }
    });

    // @spec NC-ZOO-VIEW-015
    test("fatal: a request that needs a simulation, sent before create succeeded, is answered by a fatal reply and changes nothing", async () => {
        const { server, send } = await boot({ slots: 0 });
        expect(server.module).toBeUndefined();
        for (const request of [{ type: "tick" }, { type: "exportImage" }, { type: "drill" }] as const) {
            const replies = send(request);
            expect(replies.map((r) => r.type), request.type).toEqual(["fatal"]);
        }
        expect(server.ingressLog.length).toBe(0);
    });

    // @spec NC-ZOO-VIEW-014
    test("an empty genesis creates an empty table at tick 0 (the headless frame test starts there)", async () => {
        const { server, created } = await boot({ genesis: new Uint8Array(0) });
        expect(tables(created)[0]!.tick).toBe(0n);
        expect(tables(created)[0]!.alive).toEqual([0, 0, 0, 0]);
        expect(server.ingressLog.length).toBe(0);
    });
});

describe("tick", () => {
    // @spec NC-ZOO-VIEW-001
    test("a tick request ingests the TICK for current_tick and answers with a table that answers the tick, with the time the ingests took", async () => {
        const { server, send } = await boot();
        const before = server.module!.currentTick();
        const [t] = tables(send({ type: "tick" }));
        expect(t!.answers).toBe("tick");
        expect(t!.tick).toBe(before + 1n);
        expect(server.module!.currentTick()).toBe(before + 1n);
        expect(t!.tickMs).toBeGreaterThanOrEqual(0);
        expect(Number.isFinite(t!.tickMs)).toBe(true);
        const [record] = logged(server, GENESIS_RECORDS);
        expect(record).toMatchObject({ status: Status.Tick, sequenceId: before, timestampNs: before * TICK_NS });
    });

    // @spec NC-ZOO-VIEW-001, NC-ZOO-VIEW-003
    test("a CHECKPOINT for the next epoch immediately precedes the TICK whose sequence_id is a positive multiple of 40; no other record is ingested", async () => {
        const { server, tick } = await boot();
        const base = server.module!.currentTick();
        const ticks = Number(80n - base) + 1; // through TICK 80
        tick(ticks);
        const recs = logged(server, GENESIS_RECORDS);
        const label = (r: (typeof recs)[number]) => `${r.status === Status.Tick ? "TICK" : r.status === Status.Checkpoint ? "CHECKPOINT" : "?"} ${r.sequenceId}`;
        const labels = recs.map(label);
        expect(labels.filter((l) => l.startsWith("?"))).toEqual([]);
        expect(labels.filter((l) => l.startsWith("CHECKPOINT"))).toEqual(["CHECKPOINT 1", "CHECKPOINT 2"]);
        expect(labels.indexOf("CHECKPOINT 1") + 1).toBe(labels.indexOf("TICK 40"));
        expect(labels.indexOf("CHECKPOINT 2") + 1).toBe(labels.indexOf("TICK 80"));
        const checkpoint = recs.find((r) => r.status === Status.Checkpoint)!;
        expect(checkpoint.timestampNs).toBe(40n * TICK_NS);
        // the ticks count up from the genesis' last tick without a gap, and the module's gates dead-letter nothing
        const tickIds = recs.filter((r) => r.status === Status.Tick).map((r) => r.sequenceId);
        expect(tickIds).toEqual(Array.from({ length: ticks }, (_, k) => base + BigInt(k)));
        expect(server.module!.dlqCount()).toBe(0n);
        expect(server.module!.epoch()).toBe(2n);
    });

    // @spec NC-ZOO-VIEW-001, NC-ZOO-VIEW-003
    test("the log holds the records in ingress order: the genesis, then the ticks", async () => {
        const { server, tick } = await boot();
        tick(5);
        expect(server.ingressLog.length).toBe(GENESIS_RECORDS + 5);
        expect(server.ingressLog.bytes().subarray(0, GENESIS_RECORDS * RECORD)).toEqual(genesisBytes());
    });

    // @spec NC-ZOO-VIEW-015
    test("every byte payload of a reply is a fresh copy, never a view over the module's memory", async () => {
        const { server, tick } = await boot();
        const [a] = tables(tick(1));
        expect(a!.bytes).toBeInstanceOf(ArrayBuffer);
        expect(a!.bytes).not.toBe(server.module!.exports.memory.buffer);
        expect(new Uint8Array(a!.bytes)).toEqual(new Uint8Array(server.module!.table()));
        new Uint8Array(a!.bytes).fill(0xff); // the receiver owns it: scribbling on it leaves the simulation alone
        const [b] = tables(tick(1));
        expect(new Uint8Array(b!.bytes)).toEqual(new Uint8Array(server.module!.table()));
        expect(new Uint8Array(b!.bytes).some((v) => v !== 0xff)).toBe(true);
    });

    // @spec NC-ZOO-VIEW-001
    test("the table carries the flock statistics, the epoch and the committed image's availability after a barrier", async () => {
        const { server, tick } = await boot();
        const base = Number(server.module!.currentTick());
        const replies = tables(tick(40 - (base % 40) + 1)); // through TICK 40: the barrier
        const last = replies.at(-1)!;
        expect(last.epoch).toBe(1n);
        expect(last.imageAvailable).toBe(true);
        expect(replies[0]!.imageAvailable).toBe(false);
        expect(last.stats[4]).toEqual(server.module!.flockStats());
    });
});

describe("hud", () => {
    // @spec NC-ZOO-VIEW-010
    test("while the HUD is hidden the server computes no state_root; hud { shown: true } makes every later reply carry it, and hud { shown: false } stops it again", async () => {
        const { server, send, tick } = await boot();
        const real = server.module!;
        let roots = 0;
        server.module = Object.create(real, { stateRoot: { value: () => (roots++, real.stateRoot()) } });

        const hidden = tables(tick(3));
        expect(roots).toBe(0);
        expect(hidden.every((t) => t.stateRootHex === "")).toBe(true);

        expect(send({ type: "hud", shown: true })).toEqual([]);
        const shown = tables(tick(2));
        expect(roots).toBeGreaterThan(0);
        expect(shown[1]!.stateRootHex).toMatch(/^[0-9a-f]{64}$/);
        expect(shown[1]!.stateRootHex).toBe(hex(real.stateRoot()));
        expect(shown[0]!.stateRootHex).not.toBe(shown[1]!.stateRootHex); // recomputed after every sim tick

        expect(send({ type: "hud", shown: false })).toEqual([]);
        const rootsBefore = roots;
        expect(tables(tick(2)).every((t) => t.stateRootHex === "")).toBe(true);
        expect(roots).toBe(rootsBefore);
    });
});

describe("action", () => {
    // @spec NC-ZOO-VIEW-008
    test("spawnBoids spawns 64 boids on the golden-angle disc around the air point, climbing away, species k mod 4, into the lowest dead slots at or above 64", async () => {
        const { server, send, tick } = await boot();
        tick(1);
        const m = server.module!;
        const tickNow = m.currentTick();
        const expectedSlots: number[] = [];
        for (let s = m.lowestDeadSlot(64); expectedSlots.length < 64; s = m.lowestDeadSlot(s + 1)) expectedSlots.push(s);
        const from = server.ingressLog.length;

        const replies = send({ type: "action", kind: "spawnBoids", airPoint: AIR });
        expect(replies.map((r) => r.type)).toEqual(["table"]); // the live table changed
        expect(tables(replies)[0]!.answers).toBe("action");
        const recs = logged(server, from);
        expect(recs.length).toBe(64);
        const golden = Math.PI * (3 - Math.sqrt(5));
        recs.forEach((r, k) => {
            const radius = 1_000_000 * Math.sqrt((k + 0.5) / 64);
            const angle = k * golden;
            expect(r.category, `k ${k}`).toBe(Cmd.Spawn);
            expect(r.domainId, `k ${k}`).toBe(expectedSlots[k]!);
            expect(r.targetEntity, `k ${k}`).toBe(expectedSlots[k]!);
            expect(r.posX, `k ${k} x`).toBe(Math.round(AIR.x + radius * Math.cos(angle)) + 0);
            expect(r.posY, `k ${k} y`).toBe(Math.round(AIR.y + radius * Math.sin(angle)) + 0);
            expect(r.posZ, `k ${k} z`).toBe(AIR.z);
            expect(r.velX, `k ${k} vx`).toBe(Math.round(1500 * Math.cos((2 * Math.PI * k) / 64)) + 0); // `+ 0`: no negative zero
            expect(r.velY, `k ${k} vy`).toBe(Math.round(1500 * Math.sin((2 * Math.PI * k) / 64)) + 0);
            expect(r.velZ, `k ${k} vz`).toBe(1000);
            expect(r.amount, `k ${k}`).toBe(3); // health
            expect(r.entityType, `k ${k}`).toBe(0);
            expect(r.animState, `k ${k}`).toBe(k % 4); // species
            expect(r.playerId, `k ${k}`).toBe(1);
            expect(r.targetTick, `k ${k}`).toBe(tickNow);
        });
    });

    // @spec NC-ZOO-VIEW-008
    test("spawnBoids spawns as many boids as there are dead mobile slots and stops when none is left", async () => {
        const genesis = await smallGenesis(128, 40);
        const { server, send } = await boot({ slots: 128, genesis });
        const m = server.module!;
        let dead = 0;
        for (let s = m.lowestDeadSlot(64); s >= 0; s = m.lowestDeadSlot(s + 1)) dead++;
        expect(dead).toBeGreaterThan(0);
        expect(dead).toBeLessThan(64);
        const from = server.ingressLog.length;
        send({ type: "action", kind: "spawnBoids", airPoint: AIR });
        expect(logged(server, from).length).toBe(dead);
        expect(m.lowestDeadSlot(64)).toBe(-1);
        // a second press has no slot to spawn into: nothing is ingested and the reply is a status
        const again = send({ type: "action", kind: "spawnBoids", airPoint: AIR });
        expect(again.map((r) => r.type)).toEqual(["status"]);
        expect(logged(server, from).length).toBe(dead);
    });

    // @spec NC-ZOO-VIEW-008
    test("spawnPredator spawns a hunter at the air point at rest, health 1, anim_state 0, into the lowest dead slot at or above 64", async () => {
        const { server, send, tick } = await boot();
        tick(1);
        const m = server.module!;
        const slot = m.lowestDeadSlot(64);
        const from = server.ingressLog.length;
        const predators = m.alive(1);
        const replies = send({ type: "action", kind: "spawnPredator", airPoint: AIR });
        expect(replies.map((r) => r.type)).toEqual(["table"]);
        const recs = logged(server, from);
        expect(recs.length).toBe(1);
        expect(recs[0]).toMatchObject({
            category: Cmd.Spawn, domainId: slot, targetEntity: slot, entityType: 1, animState: 0, amount: 1, playerId: 1,
            posX: AIR.x, posY: AIR.y, posZ: AIR.z, velX: 0, velY: 0, velZ: 0, targetTick: m.currentTick(),
        });
        expect(m.alive(1)).toBe(predators + 1);
    });

    // @spec NC-ZOO-VIEW-008
    test("pulse is an ABILITY with the alive boid nearest the air point (three-dimensional) as subject and target; with no boid it ingests nothing", async () => {
        const { server, send, tick } = await boot();
        tick(1);
        const nearest = server.module!.entityNear(AIR.x, AIR.y, AIR.z);
        expect(nearest).toBeGreaterThanOrEqual(0);
        const from = server.ingressLog.length;
        send({ type: "action", kind: "pulse", airPoint: AIR });
        const recs = logged(server, from);
        expect(recs.length).toBe(1);
        expect(recs[0]).toMatchObject({ category: Cmd.Ability, domainId: nearest, targetEntity: nearest, playerId: 1, targetTick: server.module!.currentTick() });

        const empty = await boot({ slots: 128, genesis: await smallGenesis(128, 0) });
        expect(empty.server.module!.entityNear(AIR.x, AIR.y, AIR.z)).toBe(-1);
        const before = empty.server.ingressLog.length;
        expect(empty.send({ type: "action", kind: "pulse", airPoint: AIR }).map((r) => r.type)).toEqual(["status"]);
        expect(empty.server.ingressLog.length).toBe(before);
    });

    // @spec NC-ZOO-VIEW-008
    test("despawnPredators despawns every alive predator listed by nz_slots_of_type, and no boid and no tree", async () => {
        const { server, send, tick } = await boot();
        tick(1);
        send({ type: "action", kind: "spawnPredator", airPoint: AIR });
        send({ type: "action", kind: "spawnPredator", airPoint: AIR });
        const m = server.module!;
        const predators = m.slotsOfType(1);
        expect(predators.length).toBeGreaterThanOrEqual(2);
        const [boids, trees] = [m.alive(0), m.alive(3)];
        const from = server.ingressLog.length;
        const replies = send({ type: "action", kind: "despawnPredators", airPoint: AIR });
        expect(replies.map((r) => r.type)).toEqual(["table"]);
        const recs = logged(server, from);
        expect(recs.map((r) => r.category)).toEqual(predators.map(() => Cmd.Despawn));
        expect(recs.map((r) => r.domainId)).toEqual(predators);
        expect(recs.every((r) => r.targetEntity === r.domainId && r.playerId === 1 && r.targetTick === m.currentTick())).toBe(true);
        expect([m.alive(1), m.alive(0), m.alive(3)]).toEqual([0, boids, trees]);
    });

    // @spec NC-ZOO-VIEW-008
    test("poison ingests a poison record, which the DLQ isolates with reason 1; the live table did not change, so the reply is a status", async () => {
        const { server, send, tick } = await boot();
        tick(1);
        const dlq = server.module!.dlqCount();
        const from = server.ingressLog.length;
        const replies = send({ type: "action", kind: "poison", airPoint: AIR });
        expect(replies.map((r) => r.type)).toEqual(["status"]);
        const status = statuses(replies)[0]!;
        expect(status.answers).toBe("action");
        expect(logged(server, from).map((r) => r.status)).toEqual([Status.Poison]);
        expect(status.dlqCount).toBe(dlq + 1n);
        expect(status.lastDlqReason).toBe(1);
        expect(server.module!.lastDlqReason()).toBe(1);
    });

    // @spec NC-ZOO-VIEW-009
    test("the audio ring is drained after every request and the events ride the reply: a predator spawn reports one ROAR at its position", async () => {
        const { server, send } = await boot();
        const [t] = tables(send({ type: "action", kind: "spawnPredator", airPoint: AIR }));
        const roars = t!.audio.filter((e) => e.soundPatchId === 4);
        expect(roars.length).toBe(1);
        expect(roars[0]).toMatchObject({
            posXMm: Math.trunc(AIR.x / 1000), posYMm: Math.trunc(AIR.y / 1000), posZMm: Math.trunc(AIR.z / 1000),
        });
        expect(server.module!.audioDrain(1024)).toEqual([]); // nothing is left in the ring
        // a reply that follows reports only what happened since
        expect(tables(send({ type: "action", kind: "despawnPredators", airPoint: AIR }))[0]!.audio.every((e) => e.soundPatchId !== 4)).toBe(true);
    });

    // @spec NC-ZOO-VIEW-009
    test("audio events drained by a status reply are not lost: the next table reports them", async () => {
        const { server, send } = await boot();
        const real = server.module!;
        // a double that reports one event on its first drain after the request, as a command applied at ingest would
        let pending = [{ tickId: 0n, posXMm: 1, posYMm: 2, posZMm: 3, soundPatchId: 1, pitchOffsetCents: 0, gainMilliDb: 0, flags: 2, sourceEntityId: 70 }];
        server.module = Object.create(real, { audioDrain: { value: () => pending.splice(0) } });
        const status = send({ type: "action", kind: "poison", airPoint: AIR });
        expect(status.map((r) => r.type)).toEqual(["status"]);
        const [next] = tables(send({ type: "tick" }));
        expect(next!.audio.map((e) => e.sourceEntityId)).toEqual([70]);
        expect(tables(send({ type: "tick" }))[0]!.audio).toEqual([]);
    });
});

describe("scrub", () => {
    // @spec NC-ZOO-VIEW-011
    test("enter answers a scrubFrame of ring slot current_tick; left and right move the scrub tick and clamp inside [window low, current_tick] with no reply at a bound; exit answers the live table", async () => {
        const { server, send, tick } = await boot();
        tick(12);
        const m = server.module!;
        const now = m.currentTick();
        const low = m.windowLow();

        const enter = only(send({ type: "scrub", op: "enter" }), "scrubFrame") as ScrubFrameReply;
        expect(enter.tick).toBe(now);
        expect(new Uint8Array(enter.bytes)).toEqual(new Uint8Array(m.ringSlot(now)!));
        expect(send({ type: "scrub", op: "enter" })).toEqual([]); // already scrubbing

        const left = only(send({ type: "scrub", op: "left" }), "scrubFrame") as ScrubFrameReply;
        expect(left.tick).toBe(now - 1n);
        expect(new Uint8Array(left.bytes)).toEqual(new Uint8Array(m.ringSlot(now - 1n)!));
        for (let i = 0; i < 60; i++) send({ type: "scrub", op: "left" });
        expect(send({ type: "scrub", op: "left" })).toEqual([]); // clamped at the window's low bound
        expect(server.scrub.tick).toBe(low);
        const right = only(send({ type: "scrub", op: "right" }), "scrubFrame") as ScrubFrameReply;
        expect(right.tick).toBe(low + 1n);
        for (let i = 0; i < 60; i++) send({ type: "scrub", op: "right" });
        expect(send({ type: "scrub", op: "right" })).toEqual([]); // clamped at current_tick
        expect(server.scrub.tick).toBe(now);

        const exit = send({ type: "scrub", op: "exit" });
        expect(exit.map((r) => r.type)).toEqual(["table"]);
        expect(tables(exit)[0]!.answers).toBe("scrub");
        expect(new Uint8Array(tables(exit)[0]!.bytes)).toEqual(new Uint8Array(m.table()));
        expect(server.scrub.active).toBe(false);
        expect(send({ type: "scrub", op: "exit" })).toEqual([]); // not scrubbing
        expect(send({ type: "scrub", op: "left" })).toEqual([]);
    });

    // @spec NC-ZOO-VIEW-011
    test("late, with s < current_tick, issues SET_VELOCITY (1500, 0, 0) at target_tick = s on the live table's boid nearest the air point and answers a table with the verify line naming s and the window", async () => {
        const { server, send, tick } = await boot();
        tick(12);
        send({ type: "hud", shown: true });
        tick(1);
        send({ type: "scrub", op: "enter" });
        for (let i = 0; i < 5; i++) send({ type: "scrub", op: "left" });
        const m = server.module!;
        const s = server.scrub.tick;
        expect(s).toBe(m.currentTick() - 5n);
        const nearest = m.entityNear(AIR.x, AIR.y, AIR.z);
        const before = hex(m.stateRoot());
        const from = server.ingressLog.length;

        const replies = send({ type: "scrub", op: "late", airPoint: AIR });
        expect(replies.map((r) => r.type)).toEqual(["table"]);
        const t = tables(replies)[0]!;
        expect(t.answers).toBe("scrub");
        const recs = logged(server, from);
        expect(recs.length).toBe(1);
        expect(recs[0]).toMatchObject({ category: Cmd.SetVelocity, velX: 1500, velY: 0, velZ: 0, playerId: 1, targetTick: s, domainId: nearest, targetEntity: nearest });
        expect(t.stateRootHex).toBe(hex(m.stateRoot()));
        expect(t.stateRootHex).not.toBe(before);
        expect([t.windowLow, t.windowHigh]).toEqual([m.windowLow(), m.currentTick()]);
        expect(t.verifyLine).toContain(String(s));
        expect(t.verifyLine).toContain(`[${m.windowLow()}, ${m.currentTick()}]`);
        expect(server.scrub.active).toBe(true); // the late command does not end the scrub
    });

    // @spec NC-ZOO-VIEW-011
    test("late at s = current_tick, or while not scrubbing, issues nothing", async () => {
        const { server, send, tick } = await boot();
        tick(6);
        const from = server.ingressLog.length;
        expect(send({ type: "scrub", op: "late", airPoint: AIR })).toEqual([]);
        send({ type: "scrub", op: "enter" });
        expect(send({ type: "scrub", op: "late", airPoint: AIR })).toEqual([]);
        expect(server.ingressLog.length).toBe(from);
    });

    // @spec NC-ZOO-VIEW-011
    test("commands are still accepted and logged while scrubbing", async () => {
        const { server, send, tick } = await boot();
        tick(6);
        send({ type: "scrub", op: "enter" });
        const tickNow = server.module!.currentTick();
        const from = server.ingressLog.length;
        const replies = send({ type: "action", kind: "spawnPredator", airPoint: AIR });
        expect(replies.map((r) => r.type)).toEqual(["table"]);
        expect(logged(server, from).map((r) => r.category)).toEqual([Cmd.Spawn]);
        expect(server.module!.currentTick()).toBe(tickNow);
        expect(server.scrub.active).toBe(true);
    });
});

describe("export, import and the restore drill", () => {
    // @spec NC-ZOO-VIEW-012
    test("exportImage before the first barrier answers a status whose verify line says so; after it, a file named murmuration-epoch-E.bin with the committed image", async () => {
        const { server, send, tick } = await boot();
        tick(2);
        const none = send({ type: "exportImage" });
        expect(none.map((r) => r.type)).toEqual(["status"]);
        expect(statuses(none)[0]!.verifyLine).toMatch(/no committed image/);
        expect(statuses(none)[0]!.imageAvailable).toBe(false);

        tick(45);
        const file = only(send({ type: "exportImage" }), "file") as FileReply;
        expect(file.name).toBe("murmuration-epoch-1.bin");
        expect(new Uint8Array(file.bytes)).toEqual(new Uint8Array(server.module!.image()));
        expect(file.bytes).not.toBe(server.module!.exports.memory.buffer);
    });

    // @spec NC-ZOO-VIEW-003, NC-ZOO-VIEW-012
    test("exportIngress answers the log, named murmuration-ingress.bin while the base is 0", async () => {
        const { server, send, tick } = await boot();
        tick(5);
        const file = only(send({ type: "exportIngress" }), "file") as FileReply;
        expect(file.name).toBe("murmuration-ingress.bin");
        expect(new Uint8Array(file.bytes)).toEqual(server.ingressLog.bytes());
    });

    // @spec NC-ZOO-VIEW-003, NC-ZOO-VIEW-022
    test("a log trimmed at a barrier is named murmuration-ingress-from-B.bin and the table reports the base", async () => {
        const { server, send, tick } = await boot();
        server.ingressLog.cap = 10; // the constant is 2^20 records; a test cannot fill that
        const replies = tables(tick(45));
        const base = server.ingressLog.base;
        expect(base).toBeGreaterThan(10);
        expect(replies.at(-1)!.logBase).toBe(base);
        expect((only(send({ type: "exportIngress" }), "file") as FileReply).name).toBe(`murmuration-ingress-from-${base}.bin`);
    });

    // @spec NC-ZOO-VIEW-012
    test("import of a valid image restores the module, refreshes the committed image, reconciles the log, ends the scrub and answers a table with the outcome; a refused file answers a status and leaves everything alone", async () => {
        const { server, send, tick } = await boot();
        tick(45);
        const image = new Uint8Array((only(send({ type: "exportImage" }), "file") as FileReply).bytes);
        const offset = Number(new DataView(image.buffer).getBigUint64(40, true));
        tick(45);
        expect(server.ingressLog.length).toBeGreaterThan(offset);
        send({ type: "scrub", op: "enter" });
        expect(server.scrub.active).toBe(true);

        const root = hex(server.module!.stateRoot());
        const garbage = send({ type: "import", bytes: new Uint8Array(8192).fill(0xab).buffer });
        expect(garbage.map((r) => r.type)).toEqual(["status"]);
        expect(statuses(garbage)[0]!.answers).toBe("import");
        expect(statuses(garbage)[0]!.verifyLine).toMatch(/import refused/);
        expect(hex(server.module!.stateRoot())).toBe(root);
        expect(server.scrub.active).toBe(true);

        const ok = send({ type: "import", bytes: image.slice().buffer });
        expect(ok.map((r) => r.type)).toEqual(["table"]);
        const t = tables(ok)[0]!;
        expect(t.answers).toBe("import");
        expect(t.epoch).toBe(1n);
        expect(t.verifyLine).toMatch(/restored epoch 1/);
        expect(server.ingressLog.length).toBe(offset);
        expect(server.scrub.active).toBe(false);
        expect(new Uint8Array(t.bytes)).toEqual(new Uint8Array(server.module!.table()));
        expect(new Uint8Array((only(send({ type: "exportImage" }), "file") as FileReply).bytes)).toEqual(image);
    });

    // @spec NC-ZOO-VIEW-013
    test("drill rebuilds the module from the committed image plus the log tail, keeps the log as it is, ends the scrub and reports a matching state_root; before any barrier it re-ingests the whole log", async () => {
        for (const ticks of [10, 55]) {
            const { server, send, tick } = await boot();
            tick(ticks);
            const old = server.module!;
            const root = hex(old.stateRoot());
            const log = server.ingressLog.bytes();
            send({ type: "scrub", op: "enter" });
            const replies = send({ type: "drill" });
            expect(replies.map((r) => r.type), `ticks ${ticks}`).toEqual(["table"]);
            const t = tables(replies)[0]!;
            expect(t.answers).toBe("drill");
            expect(server.module).not.toBe(old);
            expect(hex(server.module!.stateRoot())).toBe(root);
            expect(t.verifyLine).toMatch(/state_root matches/);
            expect(server.ingressLog.bytes()).toEqual(log);
            expect(server.scrub.active).toBe(false);
            expect(new Uint8Array(t.bytes)).toEqual(new Uint8Array(server.module!.table()));
        }
    });

    // @spec NC-ZOO-VIEW-012, NC-ZOO-VIEW-013, NC-ZOO-VIEW-022
    test("an image from another stream clears the log to the image's offset, and a drill after further ticks replays exactly the records since the import and matches", async () => {
        const foreign = await boot({ genesis: await smallGenesis(SLOTS, 100) });
        foreign.tick(45);
        const image = new Uint8Array((only(foreign.send({ type: "exportImage" }), "file") as FileReply).bytes);
        const offset = Number(new DataView(image.buffer).getBigUint64(40, true));

        const { server, send, tick } = await boot();
        tick(45);
        expect(server.ingressLog.length).toBeGreaterThan(offset); // the offset falls inside this log, on a record of another stream
        const t = tables(send({ type: "import", bytes: image.slice().buffer }))[0]!;
        expect(t.verifyLine).toMatch(/ingress log cleared/);
        expect([server.ingressLog.base, server.ingressLog.length]).toEqual([offset, 0]);
        expect(t.logBase).toBe(offset);
        expect((only(send({ type: "exportIngress" }), "file") as FileReply).name).toBe(`murmuration-ingress-from-${offset}.bin`);

        // the restored module stands at tick 40, a checkpoint boundary: the first tick request commits epoch 2 (a CHECKPOINT at
        // stream index offset, a new committed image at offset + 1) and then runs TICKs 40, 41 and 42
        tick(3);
        expect(server.ingressLog.length).toBe(4);
        const drill = tables(send({ type: "drill" }))[0]!;
        expect(drill.verifyLine).toMatch(/restored epoch 2, replayed 3 records, state_root matches/);
    });

    // @spec NC-ZOO-VIEW-012, NC-ZOO-VIEW-013, NC-ZOO-VIEW-022
    test("the exhibit's own image imported after barriers trimmed the log past it clears the log to the image's offset; a drill then matches", async () => {
        const { server, send, tick } = await boot();
        server.ingressLog.cap = 10;
        tick(45); // epoch 1 at tick 40 trims the log to its offset
        const image = new Uint8Array((only(send({ type: "exportImage" }), "file") as FileReply).bytes);
        const offset = Number(new DataView(image.buffer).getBigUint64(40, true));
        tick(45); // epoch 2 at tick 80 trims again: record offset − 1 is gone
        expect(server.ingressLog.base).toBeGreaterThan(offset);
        const t = tables(send({ type: "import", bytes: image.slice().buffer }))[0]!;
        expect(t.verifyLine).toMatch(/ingress log cleared/);
        expect([server.ingressLog.base, server.ingressLog.length]).toEqual([offset, 0]);
        tick(3);
        expect(tables(send({ type: "drill" }))[0]!.verifyLine).toMatch(/state_root matches/);
    });

    // @spec NC-ZOO-VIEW-015
    test("destroy frees the module and answers nothing", async () => {
        const { server, send } = await boot();
        expect(send({ type: "destroy" })).toEqual([]);
        expect(server.module).toBeUndefined();
    });
});
