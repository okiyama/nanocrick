import { expect, setDefaultTimeout, test } from "bun:test";
import { captureTexture } from "@dylanebert/shallot/rendering";
import { TIMEOUT } from "@dylanebert/shallot/testing";
import { UploadState } from "../src/plugin/upload";
import { Cmd, Ingest } from "../src/sim/module";
import { type Exhibit, FRAME_H, FRAME_W, withExhibit } from "./exhibit";
import { centroid, count, diffMask, differing, type Frame, showTables } from "./frames";
import { need3D } from "./helpers";
import { stats } from "./png";
import { ALIVE, HIT_FLASH, table, TYPE, VIEW_CENTER, type SynthSlot } from "./slots";

setDefaultTimeout(TIMEOUT.node);

const C = VIEW_CENTER;
const M = 1_000_000;
/** The entity type 2 once belonged to the beacon; no set draws it. */
const UNASSIGNED = 2;
const DYNAMIC = 100; // a slot in the mobile region (>= 64): only the bird set covers it
const STATIC = 10; // a slot in the static region (< 64): covered by the bird and tree sets

/**
 * An exhibit one sim tick in and two thirds of a table period after the newest upload (alpha 2/3 on every later frame
 * that advances no time, no sim tick completed since), with a warm first frame.
 */
async function open(x: Exhibit) {
    x.ticks(3);
    x.world.step(0); // the table is uploaded at presentation time 0
    x.world.step(0.0333); // one fixed tick (4), no sim tick: alpha = 0.0333 / 0.05
    const slotCount = x.module().slotCount;
    const show = (slots: SynthSlot[]) => {
        const t = table(slotCount, slots);
        return showTables(x, t, t);
    };
    return { slotCount, show, empty: await show([]) };
}

const at = (slot: number, type: number, extra: Partial<SynthSlot> = {}): SynthSlot => ({ slot, type, x: C.x, y: C.y, z: C.z, ...extra });

// @spec NC-ZOO-VIEW-005
test("instances whose ALIVE bit is clear collapse: despawning every boid changes the frame and removes the boid pixels", async () => {
    await need3D();
    await withExhibit(async ({ world, module, ticks, camera }) => {
        ticks(6);
        world.step(0);
        const m = module();
        expect(m.alive(0)).toBeGreaterThan(0);
        const withBoids = await captureTexture(world, camera);

        // despawn every alive slot as player 1 at the current tick (the test, unlike the exhibit, may read slot bytes:
        // state_flags is word 7 of a 16-word slot, ALIVE is bit 0)
        const words = new Uint32Array(m.table().slice().buffer);
        const alive: number[] = [];
        for (let slot = 0; slot < m.slotCount; slot++) if ((words[slot * 16 + 7]! & 1) === 1) alive.push(slot);
        // a tick's input-log bucket holds 256 commands (NC-ZOO-RB-001) and genesis spawns 6,000 boids
        // (NC-ZOO-CONF-001), so the despawns go in batches of 256, one sim tick apart
        for (let from = 0; from < alive.length; from += 256) {
            for (const slot of alive.slice(from, from + 256)) {
                m.encodeCommand(Cmd.Despawn, slot, slot, 1, m.currentTick(), 0, 0, 0, 0, 0, 0, 0, 0, 0);
                expect(m.ingest(), `DESPAWN slot ${slot}`).toBe(Ingest.Applied);
            }
            ticks(3);
        }
        expect(m.alive(0) + m.alive(1) + m.alive(2) + m.alive(3)).toBe(0);
        ticks(3);
        world.step(0);
        const without = await captureTexture(world, camera);

        let diff = 0;
        for (let i = 0; i < withBoids.rgba.length; i++) if (withBoids.rgba[i] !== without.rgba[i]) diff++;
        expect(diff).toBeGreaterThan(1000);
        expect(stats(without.rgba).distinctColors).toBeLessThan(stats(withBoids.rgba).distinctColors);
    });
});

// @spec NC-ZOO-VIEW-018
test("birds are drawn only for alive BOID and PREDATOR slots (predators larger), trees only for alive TREE slots of the static region, and no marker is drawn for the retired type 2", async () => {
    await withExhibit(async (x) => {
        const { show, empty } = await open(x);
        expect(differing(empty, await show([]))).toBeLessThanOrEqual(10); // the baseline is steady
        const drawn = async (...slots: SynthSlot[]) => differing(empty, await show(slots));

        const boid = await drawn(at(DYNAMIC, TYPE.BOID));
        const predator = await drawn(at(DYNAMIC, TYPE.PREDATOR));
        expect(boid).toBeGreaterThan(40);
        expect(predator).toBeGreaterThan(2.5 * boid); // three times the size

        // a mobile-region slot of a static type is drawn by no set; a dead slot is drawn by none
        expect(await drawn(at(DYNAMIC, TYPE.TREE))).toBeLessThanOrEqual(8);
        expect(await drawn(at(DYNAMIC, TYPE.BOID, { flags: 0 }))).toBeLessThanOrEqual(8);
        expect(await drawn(at(DYNAMIC, TYPE.BOID, { flags: HIT_FLASH }))).toBeLessThanOrEqual(8); // HIT_FLASH without ALIVE

        // an unassigned type (2, once the beacon) is drawn by no set, in either region
        expect(await drawn(at(DYNAMIC, UNASSIGNED))).toBeLessThanOrEqual(8);
        expect(await drawn(at(STATIC, UNASSIGNED))).toBeLessThanOrEqual(8);

        // a boid in a static-region slot is the same boid: the tree set does not draw it
        const staticBoid = await drawn(at(STATIC, TYPE.BOID));
        expect(Math.abs(staticBoid - boid)).toBeLessThanOrEqual(0.25 * boid);

        // a static type in the static region is drawn by the tree set
        const tree = await show([at(STATIC, TYPE.TREE)]);
        expect(differing(empty, tree)).toBeGreaterThan(boid);
        // the four tree species differ in canopy scale and colour (anim_state mod 4)
        const species = [] as Frame[];
        for (let a = 0; a < 4; a++) species.push(await show([at(STATIC, TYPE.TREE, { anim: a })]));
        for (let a = 0; a < 4; a++) {
            expect(differing(species[a]!, await show([at(STATIC, TYPE.TREE, { anim: a + 4 })]))).toBeLessThanOrEqual(8);
            for (let b = a + 1; b < 4; b++) expect(differing(species[a]!, species[b]!), `species ${a} vs ${b}`).toBeGreaterThan(40);
        }
    });
});

// @spec NC-ZOO-VIEW-005
test("a fresh spawn (prev slot not ALIVE) is drawn at its curr position, not interpolated from the slot's old position", async () => {
    await withExhibit(async (x) => {
        const { slotCount, empty } = await open(x);
        const state = x.world.resource(UploadState);
        expect(state.alpha).toBeGreaterThan(0.3); // two thirds of a table period after the upload
        const bird = (extra: Partial<SynthSlot> = {}) => table(slotCount, [at(DYNAMIC, TYPE.BOID, extra)]);
        const far = { x: C.x - 4 * M, z: C.z - 2 * M };

        const fresh = await showTables(x, bird({ ...far, flags: 0 }), bird());
        const steady = await showTables(x, bird(), bird());
        expect(differing(fresh, steady)).toBeLessThanOrEqual(10);
        expect(differing(steady, empty)).toBeGreaterThan(40);
        // control: an alive prev slot at the far position does pull the interpolated bird away
        const moving = await showTables(x, bird(far), bird());
        expect(differing(moving, steady)).toBeGreaterThan(40);
    });
});

// @spec NC-ZOO-VIEW-005
test("positions interpolate in three dimensions as mix(prev, curr, alpha) between two alive tables", async () => {
    await withExhibit(async (x) => {
        const { slotCount } = await open(x);
        const alpha = x.world.resource(UploadState).alpha;
        expect(alpha).toBeGreaterThan(0.3);
        expect(alpha).toBeLessThan(0.9);
        const bird = (p: { x: number; y: number; z: number }) => table(slotCount, [at(DYNAMIC, TYPE.BOID, p)]);
        const p0 = { x: C.x - 3 * M, y: C.y + 1 * M, z: C.z - 2 * M };
        const p1 = { x: C.x + 2 * M, y: C.y - 1 * M, z: C.z + 1 * M };
        const mix = {
            x: Math.round(p0.x + (p1.x - p0.x) * alpha),
            y: Math.round(p0.y + (p1.y - p0.y) * alpha),
            z: Math.round(p0.z + (p1.z - p0.z) * alpha),
        };
        const blended = await showTables(x, bird(p0), bird(p1));
        const expected = await showTables(x, bird(mix), bird(mix));
        const atPrev = await showTables(x, bird(p0), bird(p0));
        expect(differing(blended, expected)).toBeLessThanOrEqual(30);
        expect(differing(blended, atPrev)).toBeGreaterThan(40);
        // altitude takes part: lowering prev.z by 6 m moves the interpolated bird by (1 - alpha) * 6 m
        const lowerPrev = await showTables(x, bird({ ...p0, z: p0.z - 6 * M }), bird(p1));
        expect(differing(blended, lowerPrev)).toBeGreaterThan(40);
    });
});

// @spec NC-ZOO-VIEW-005, NC-ZOO-VIEW-018
test("simulation (x, y, z) is drawn at render (x, z, -y): +x to the right, +z up, +y away from the viewer", async () => {
    await withExhibit(async (x) => {
        const { show, empty } = await open(x);
        const where = async (dx: number, dy: number, dz: number) =>
            centroid(diffMask(empty, await show([at(DYNAMIC, TYPE.PREDATOR, { x: C.x + dx, y: C.y + dy, z: C.z + dz })])));
        const centre = (await where(0, 0, 0))!;
        expect(centre).toBeDefined();
        expect(Math.abs(centre.cx - FRAME_W / 2)).toBeLessThan(0.1 * FRAME_W);
        expect(Math.abs(centre.cy - FRAME_H / 2)).toBeLessThan(0.12 * FRAME_H);
        const right = (await where(3 * M, 0, 0))!;
        expect(right.cx).toBeGreaterThan(centre.cx + 60);
        expect(Math.abs(right.cy - centre.cy)).toBeLessThan(25);
        const up = (await where(0, 0, 3 * M))!;
        expect(up.cy).toBeLessThan(centre.cy - 50);
        expect(Math.abs(up.cx - centre.cx)).toBeLessThan(25);
        // farther along +y the bird shrinks: sim y is depth
        const farther = await show([at(DYNAMIC, TYPE.PREDATOR, { y: C.y + 6 * M })]);
        expect(count(diffMask(empty, farther))).toBeLessThan(0.7 * count(diffMask(empty, await show([at(DYNAMIC, TYPE.PREDATOR)]))));
    });
});

// @spec NC-ZOO-VIEW-005
test("a bird's heading and pitch follow the interpolated three-dimensional velocity", async () => {
    await withExhibit(async (x) => {
        const { show } = await open(x);
        const fly = (vx: number, vy: number, vz: number) => show([at(DYNAMIC, TYPE.PREDATOR, { vx, vy, vz })]);
        const east = await fly(3000, 0, 0);
        const away = await fly(0, 3000, 0);
        const up = await fly(0, 0, 3000);
        const west = await fly(-3000, 0, 0);
        expect(differing(east, away)).toBeGreaterThan(40);
        expect(differing(east, up)).toBeGreaterThan(40);
        expect(differing(away, up)).toBeGreaterThan(40);
        expect(differing(east, west)).toBeGreaterThan(40);
    });
});

// @spec NC-ZOO-VIEW-017
test("a HIT_FLASH instance is drawn white: brighter and less saturated than the same bird unflashed", async () => {
    await withExhibit(async (x) => {
        const { show, empty } = await open(x);
        const plain = await show([at(DYNAMIC, TYPE.PREDATOR)]);
        const flash = await show([at(DYNAMIC, TYPE.PREDATOR, { flags: ALIVE | HIT_FLASH })]);
        const mask = diffMask(empty, plain);
        expect(count(mask)).toBeGreaterThan(100);
        const measure = (f: Frame) => {
            let luma = 0;
            let sat = 0;
            let n = 0;
            for (let i = 0; i < mask.length; i++) {
                if (!mask[i]) continue;
                const [r, g, b] = [f.rgba[i * 4]!, f.rgba[i * 4 + 1]!, f.rgba[i * 4 + 2]!];
                const hi = Math.max(r, g, b);
                luma += 0.2126 * r + 0.7152 * g + 0.0722 * b;
                sat += hi === 0 ? 0 : (hi - Math.min(r, g, b)) / hi;
                n++;
            }
            return { luma: luma / n, sat: sat / n };
        };
        const [p, f] = [measure(plain), measure(flash)];
        expect(f.luma).toBeGreaterThan(p.luma);
        expect(f.sat).toBeLessThan(p.sat);
    });
});
