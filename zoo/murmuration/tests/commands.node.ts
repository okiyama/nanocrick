import { expect, setDefaultTimeout, test } from "bun:test";
import { pointerMove, pressKey, releaseKey } from "@dylanebert/shallot/input";
import { TIMEOUT } from "@dylanebert/shallot/testing";
import { type Exhibit, withExhibit } from "./exhibit";
import { ground, POINTER } from "./pointer";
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

// @spec NC-ZOO-VIEW-008
test("Space spawns 64 boids in a 1 m disc at the pointer, speed 1500 mm/s spread over the circle, into the lowest dead slots", async () => {
    await withExhibit((x) => {
        x.ticks(3);
        const g = ground(x);
        const m = x.module();
        const expected: number[] = [];
        for (let s = m.lowestDeadSlot(0); expected.length < 64; s = m.lowestDeadSlot(s + 1)) expected.push(s);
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
            expect(Math.hypot(r.posX - g.x, r.posY - g.y)).toBeLessThanOrEqual(1_000_000 + 2);
            expect(near(Math.hypot(r.velX, r.velY), 1500, 3)).toBe(true);
            quadrants.add((r.velX >= 0 ? 1 : 0) + (r.velY >= 0 ? 2 : 0));
        }
        expect(quadrants.size).toBe(4);
        expect(new Set(recs.map((r) => `${r.velX},${r.velY}`)).size).toBe(64);
    });
});

// @spec NC-ZOO-VIEW-008
test("KeyP spawns a predator and KeyB a beacon at the pointer, KeyX despawns every predator and beacon", async () => {
    await withExhibit((x) => {
        x.ticks(3);
        const g = ground(x);
        const m = x.module();
        const [p] = press(x, "KeyP");
        expect(p).toMatchObject({ category: 1, entityType: 1, amount: 1, animState: 0, posX: g.x, posY: g.y, playerId: 1 });
        expect(p!.targetTick).toBe(m.currentTick());
        expect(p!.domainId).toBe(p!.targetEntity);

        const [b] = press(x, "KeyB");
        expect(b).toMatchObject({ category: 1, entityType: 2, posX: g.x, posY: g.y, playerId: 1 });
        expect(b!.amount).toBeGreaterThan(0);
        expect(b!.domainId).not.toBe(p!.domainId);
        expect(m.alive(1)).toBe(1);
        expect(m.alive(2)).toBe(1);

        const despawns = press(x, "KeyX");
        expect(despawns.map((r) => r.category)).toEqual([4, 4]);
        expect(new Set(despawns.map((r) => r.domainId))).toEqual(new Set([p!.domainId, b!.domainId]));
        expect(m.alive(1)).toBe(0);
        expect(m.alive(2)).toBe(0);
    });
});

// @spec NC-ZOO-VIEW-008
test("KeyE pulses with the alive boid nearest the pointer as subject and target", async () => {
    await withExhibit((x) => {
        x.ticks(3);
        const g = ground(x);
        const nearest = x.module().entityNear(g.x, g.y);
        expect(nearest).toBeGreaterThanOrEqual(0);
        const recs = press(x, "KeyE");
        expect(recs.length).toBe(1);
        expect(recs[0]).toMatchObject({ category: 5, domainId: nearest, targetEntity: nearest, playerId: 1 });
        expect(recs[0]!.targetTick).toBe(x.module().currentTick());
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
