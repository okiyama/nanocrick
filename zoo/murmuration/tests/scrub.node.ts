import { expect, setDefaultTimeout, test } from "bun:test";
import { pointerMove, pressKey, releaseKey } from "@dylanebert/shallot/input";
import { TIMEOUT } from "@dylanebert/shallot/testing";
import { type Exhibit, withExhibit } from "./exhibit";
import { hudState } from "../src/plugin/hud";
import { need3D } from "./helpers";
import { airOf, POINTER } from "./pointer";
import { decodeAll } from "./records";
import { type TableWrite, spyTableWrites } from "./spy";

setDefaultTimeout(TIMEOUT.node);

function tap(x: Exhibit, key: string) {
    pressKey(x.world, key);
    x.world.step(0);
    releaseKey(x.world, key);
}

// @spec NC-ZOO-VIEW-011
test("scrub mode stops TICK ingestion; arrows move the scrub tick inside the window and upload that ring slot into both halves; Escape returns to live", async () => {
    await withExhibit((x) => {
        const m = x.module();
        const slotBytes = m.slotCount * 64;
        const base = m.currentTick(); // the batched genesis ends with TICK G - 1 (NC-ZOO-VIEW-014, NC-ZOO-CONF-001)
        x.ticks(36); // 12 sim ticks: window [0, base + 12] (no barrier yet, base + 12 < 40)
        x.world.step(0);
        const now = m.currentTick();
        expect(now).toBe(base + 12n);

        tap(x, "KeyT");
        x.ticks(30);
        expect(m.currentTick()).toBe(now); // no TICK ingested while scrubbing

        const writes: TableWrite[] = spyTableWrites(x);
        tap(x, "ArrowLeft");
        tap(x, "ArrowLeft");
        const s = now - 2n;
        const slot = new Uint8Array(m.ringSlot(s)!);
        const last = writes.slice(-2);
        expect(new Set(last.map((w) => w.offset))).toEqual(new Set([0, slotBytes])); // both halves
        for (const w of last) expect(w.bytes).toEqual(slot);

        for (let i = 0; i < 40; i++) tap(x, "ArrowLeft"); // clamps at windowLow
        expect(writes.at(-1)!.bytes).toEqual(new Uint8Array(m.ringSlot(m.windowLow())!));
        for (let i = 0; i < 40; i++) tap(x, "ArrowRight"); // clamps at current_tick
        expect(writes.at(-1)!.bytes).toEqual(new Uint8Array(m.table()));

        tap(x, "Escape");
        x.ticks(3);
        expect(m.currentTick()).toBe(now + 1n); // live again
    });
});

// @spec NC-ZOO-VIEW-011
test("Enter at s < current_tick issues a late SET_VELOCITY (1500, 0, 0) at target_tick = s on the alive boid nearest the air point, and the HUD then shows the replayed state_root and the admitting window", async () => {
    await need3D();
    await withExhibit((x) => {
        const m = x.module();
        x.ticks(36);
        x.world.step(0);
        tap(x, "KeyH"); // the HUD is shown: the server reports the state_root with every later reply
        x.ticks(3);
        x.world.step(0);
        tap(x, "KeyT");
        for (let i = 0; i < 5; i++) tap(x, "ArrowLeft");
        const s = m.currentTick() - 5n;
        pointerMove(x.world, POINTER.x, POINTER.y);
        const g = airOf(x);
        const nearest = m.entityNear(g.x, g.y, g.z);
        const rootBefore = hudState(x.world).stateRoot;
        expect(rootBefore).toBe(Buffer.from(m.stateRoot()).toString("hex"));
        const logBefore = x.server.ingressLog.length;
        tap(x, "Enter");
        const recs = decodeAll(x.server.ingressLog.bytes(), logBefore);
        expect(recs.length).toBe(1);
        const r = recs[0]!;
        expect(r).toMatchObject({ category: 2, velX: 1500, velY: 0, velZ: 0, playerId: 1, targetTick: s });
        expect(r.targetEntity).toBe(r.domainId);
        expect(r.domainId).toBe(nearest);

        // the late command rolled back and replayed: the HUD shows the replayed root and the window that admitted it
        const h = hudState(x.world);
        expect(h.stateRoot).toBe(Buffer.from(m.stateRoot()).toString("hex"));
        expect(h.stateRoot).not.toBe(rootBefore);
        expect([h.windowLow, h.windowHigh]).toEqual([m.windowLow(), m.currentTick()]);
        expect(h.verifyLine.length).toBeGreaterThan(0);
        expect(h.verifyLine).toContain(String(s));
    });
});

// @spec NC-ZOO-VIEW-011
test("commands are still accepted and logged while scrub mode is active, and no TICK is ingested", async () => {
    await need3D();
    await withExhibit((x) => {
        const m = x.module();
        x.ticks(36);
        x.world.step(0);
        tap(x, "KeyT");
        const tick = m.currentTick();
        const resident = m.alive(1); // the genesis' harrier
        expect(resident).toBe(1);
        const before = x.server.ingressLog.length;
        pointerMove(x.world, POINTER.x, POINTER.y);
        tap(x, "KeyP");
        x.ticks(9);
        const recs = decodeAll(x.server.ingressLog.bytes(), before);
        expect(recs.map((r) => r.category)).toEqual([1]); // the predator SPAWN only
        expect(recs[0]).toMatchObject({ entityType: 1, targetTick: tick });
        expect(m.currentTick()).toBe(tick);
        expect(m.alive(1)).toBe(resident + 1);
    });
});

// @spec NC-ZOO-VIEW-011
test("Enter at s = current_tick issues nothing", async () => {
    await withExhibit((x) => {
        x.ticks(36);
        x.world.step(0);
        tap(x, "KeyT");
        const logBefore = x.server.ingressLog.length;
        tap(x, "Enter");
        expect(x.server.ingressLog.length).toBe(logBefore);
    });
});
