import { expect, setDefaultTimeout, test } from "bun:test";
import { pointerMove, pressKey, releaseKey } from "@dylanebert/shallot/input";
import { TIMEOUT } from "@dylanebert/shallot/testing";
import { type Exhibit, withExhibit } from "./exhibit";
import { need3D, readConsts } from "./helpers";
import { airOf, POINTER } from "./pointer";
import { decodeAll, type Rec } from "./records";

setDefaultTimeout(TIMEOUT.node);

/** Press `key` once with the pointer at POINTER and return the records ingested by that frame. */
function press(x: Exhibit, key: string): Rec[] {
    const before = x.host.ingressLog.length;
    pointerMove(x.world, POINTER.x, POINTER.y);
    pressKey(x.world, key);
    x.world.step(0);
    releaseKey(x.world, key);
    return decodeAll(x.host.ingressLog.bytes(), before);
}

const near = (a: number, b: number, tol: number) => Math.abs(a - b) <= tol;
/** The camera ray starts on the near plane, not at the eye: positions at the air point are accepted within this many micrometres. */
const SLACK = 250_000;

// @spec NC-ZOO-VIEW-008
test("Space spawns 64 boids in a 1 m disc at the air point with speed 1500 mm/s spread over the circle and vel_z +1000, into the lowest dead slots at or above 64", async () => {
    await need3D();
    await withExhibit((x) => {
        x.ticks(3);
        const g = airOf(x);
        const m = x.module();
        const expected: number[] = [];
        for (let s = m.lowestDeadSlot(64); expected.length < 64; s = m.lowestDeadSlot(s + 1)) expected.push(s);
        expect(expected[0]!).toBeGreaterThanOrEqual(64);
        const tick = m.currentTick();

        const recs = press(x, "Space");
        expect(recs.length).toBe(64);
        expect(recs.map((r) => r.domainId)).toEqual(expected);
        const quadrants = new Set<number>();
        for (const r of recs) {
            expect(r.category).toBe(1);
            expect(r.entityType).toBe(0);
            expect(r.amount).toBe(3);
            expect(r.playerId).toBe(1);
            expect(r.targetTick).toBe(tick);
            expect(r.targetEntity).toBe(r.domainId);
            expect(Math.hypot(r.posX - g.x, r.posY - g.y, r.posZ - g.z)).toBeLessThanOrEqual(1_000_000 + SLACK);
            expect(near(Math.hypot(r.velX, r.velY), 1500, 3)).toBe(true);
            expect(r.velZ).toBe(1000);
            quadrants.add((r.velX >= 0 ? 1 : 0) + (r.velY >= 0 ? 2 : 0));
        }
        expect(quadrants.size).toBe(4);
        expect(new Set(recs.map((r) => `${r.velX},${r.velY}`)).size).toBe(64);
    });
});

// @spec NC-ZOO-VIEW-008
test("KeyP spawns a predator at the air point with zero velocity into a dead slot at or above 64", async () => {
    await need3D();
    await withExhibit((x) => {
        x.ticks(3);
        const g = airOf(x);
        const m = x.module();
        const slot = m.lowestDeadSlot(64);
        const recs = press(x, "KeyP");
        expect(recs.length).toBe(1);
        const p = recs[0]!;
        expect(p).toMatchObject({ category: 1, entityType: 1, amount: 1, animState: 0, playerId: 1, velX: 0, velY: 0, velZ: 0 });
        expect(p.domainId).toBe(slot);
        expect(p.targetEntity).toBe(slot);
        expect(p.targetTick).toBe(m.currentTick());
        expect(Math.hypot(p.posX - g.x, p.posY - g.y, p.posZ - g.z)).toBeLessThanOrEqual(SLACK);
        expect(m.alive(1)).toBe(1);
    });
});

// @spec NC-ZOO-VIEW-008
test("KeyB spawns a beacon at the air point's horizontal position and altitude nz_ground_z(x, y) into the lowest dead slot below 64, and nothing once the static region is full", async () => {
    await need3D();
    await withExhibit((x) => {
        x.ticks(3);
        const g = airOf(x);
        const m = x.module();
        const ex = m.exports;
        const slot = m.lowestDeadSlot(0);
        expect(slot).toBeLessThan(readConsts(ex).STATIC_SLOTS);
        const recs = press(x, "KeyB");
        expect(recs.length).toBe(1);
        const b = recs[0]!;
        expect(b).toMatchObject({ category: 1, entityType: 2, amount: 1, playerId: 1 });
        expect(b.domainId).toBe(slot);
        expect(b.targetTick).toBe(m.currentTick());
        expect(Math.hypot(b.posX - g.x, b.posY - g.y)).toBeLessThanOrEqual(SLACK);
        expect(b.posZ).toBe(ex.nz_ground_z(b.posX, b.posY));
        expect(m.alive(2)).toBe(1);

        // fill the rest of the static region, then one more press ingests nothing
        let guard = 0;
        while (m.lowestDeadSlot(0) < 64 && guard++ < 80) {
            expect(press(x, "KeyB").length).toBe(1);
        }
        expect(m.lowestDeadSlot(0)).toBeGreaterThanOrEqual(64);
        expect(press(x, "KeyB").length).toBe(0);
    });
});

// @spec NC-ZOO-VIEW-008
test("KeyX despawns every alive predator and beacon listed by nz_slots_of_type, and no tree", async () => {
    await need3D();
    await withExhibit((x) => {
        x.ticks(3);
        const m = x.module();
        const trees = m.alive(3);
        expect(trees).toBeGreaterThan(0);
        const [p] = press(x, "KeyP");
        const [b] = press(x, "KeyB");
        expect(m.alive(1)).toBe(1);
        expect(m.alive(2)).toBe(1);

        const despawns = press(x, "KeyX");
        expect(despawns.map((r) => r.category)).toEqual([4, 4]);
        expect(new Set(despawns.map((r) => r.domainId))).toEqual(new Set([p!.domainId, b!.domainId]));
        expect(despawns.every((r) => r.domainId === r.targetEntity && r.playerId === 1 && r.targetTick === m.currentTick())).toBe(true);
        expect(m.alive(1)).toBe(0);
        expect(m.alive(2)).toBe(0);
        expect(m.alive(3)).toBe(trees);
    });
});

// @spec NC-ZOO-VIEW-008
test("KeyE pulses with the alive boid nearest the air point (three-dimensional) as subject and target", async () => {
    await need3D();
    await withExhibit((x) => {
        x.ticks(3);
        const g = airOf(x);
        const nearest = x.module().entityNear(g.x, g.y, g.z);
        expect(nearest).toBeGreaterThanOrEqual(0);
        const recs = press(x, "KeyE");
        expect(recs.length).toBe(1);
        expect(recs[0]).toMatchObject({ category: 5, domainId: nearest, targetEntity: nearest, playerId: 1 });
        expect(recs[0]!.targetTick).toBe(x.module().currentTick());
    });
});

// @spec NC-ZOO-VIEW-008
test("KeyE ingests nothing when no boid is alive (nz_entity_near returns -1)", async () => {
    await need3D();
    await withExhibit((x) => {
        x.ticks(3);
        const m = x.module();
        // despawn all boids, a bucket at a time
        const words = new Uint32Array(m.table().slice().buffer);
        const boids: number[] = [];
        for (let s = 0; s < m.slotCount; s++) if ((words[s * 16 + 7]! & 1) === 1 && (words[s * 16 + 6]! & 0xffff) === 0) boids.push(s);
        for (let from = 0; from < boids.length; from += 256) {
            for (const s of boids.slice(from, from + 256)) {
                m.encodeCommand(4, s, s, 1, m.currentTick(), 0, 0, 0, 0, 0, 0, 0, 0, 0);
                m.ingest();
            }
            x.ticks(3);
        }
        expect(m.alive(0)).toBe(0);
        expect(press(x, "KeyE").length).toBe(0);
    });
});

// @spec NC-ZOO-VIEW-008
test("KeyV ingests a poison record, which the DLQ isolates with reason 1", async () => {
    await withExhibit((x) => {
        x.ticks(3);
        const dlq = x.module().dlqCount();
        const recs = press(x, "KeyV");
        expect(recs.map((r) => r.status)).toEqual([0xee]);
        expect(x.module().dlqCount()).toBe(dlq + 1n);
        expect(x.module().lastDlqReason()).toBe(1);
    });
});

// @spec NC-ZOO-VIEW-008
test("a frame without a key press ingests no command", async () => {
    await withExhibit((x) => {
        const before = x.host.ingressLog.length;
        x.world.step(0);
        expect(x.host.ingressLog.length).toBe(before);
    });
});
