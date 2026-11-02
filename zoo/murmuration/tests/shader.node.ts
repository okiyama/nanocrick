import { expect, setDefaultTimeout, test } from "bun:test";
import { captureTexture } from "@dylanebert/shallot/rendering";
import { TIMEOUT } from "@dylanebert/shallot/testing";
import { fireflyPulse, hash01, hermite } from "../src/plugin/motion";
import { CameraView } from "../src/plugin/camera-system";
import { type FrameValues, UploadState } from "../src/plugin/upload";
import { Cmd, Ingest } from "../src/sim/module";
import { type Exhibit, FRAME_H, FRAME_W, withExhibit } from "./exhibit";
import { centroid, count, diffMask, differing, type Frame, jumpTo, showTables, StillRig } from "./frames";
import { need3D } from "./helpers";
import { stats } from "./png";
import { ALIVE, HIT_FLASH, table, TYPE, VIEW_CENTER, type SynthSlot } from "./slots";

setDefaultTimeout(TIMEOUT.node);

const C = VIEW_CENTER;
const M = 1_000_000;
const DYNAMIC = 100; // a slot in the mobile region (>= 64): the bird and bug sets cover it
// a slot in the static region (< 64), covered by every set; hash01(11) is within 0.006 of hash01(100), so a bird in it flaps
// in the phase of a bird in slot 100 and the two draw the same silhouette
const STATIC = 11;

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
        // a tick's input-log bucket holds 256 commands (NC-ZOO-RB-001) and the genesis spawns 4,637 entities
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
test("birds are drawn only for alive BOID and PREDATOR slots (predators larger), trees only for alive TREE slots of the static region", async () => {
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
        expect(await drawn(at(DYNAMIC, 7))).toBeLessThanOrEqual(8); // an entity type no set knows
        expect(await drawn(at(STATIC, 7))).toBeLessThanOrEqual(8);

        // a boid in a static-region slot is the same boid: the tree set does not draw it
        const staticBoid = await drawn(at(STATIC, TYPE.BOID));
        expect(Math.abs(staticBoid - boid)).toBeLessThanOrEqual(0.15 * boid);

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

/** Mean luminance and saturation of `frame` over the pixels of `mask`. */
function measure(f: Frame, mask: Uint8Array) {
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
}

// @spec NC-ZOO-VIEW-018
test("a bird's size follows its species and kind: gull 1.5, starling 1, swift 0.8, finch 0.7, hunter 3 and harrier 2.5 relative to a starling", async () => {
    await withExhibit(async (x) => {
        const { show, empty } = await open(x);
        const drawn = async (type: number, anim: number) => differing(empty, await show([at(DYNAMIC, type, { anim })]));
        const [starling, swift, finch, gull] = [await drawn(TYPE.BOID, 0), await drawn(TYPE.BOID, 1), await drawn(TYPE.BOID, 2), await drawn(TYPE.BOID, 3)];
        const [hunter, harrier] = [await drawn(TYPE.PREDATOR, 0), await drawn(TYPE.PREDATOR, 1)];
        expect(finch).toBeGreaterThan(20);
        // the pixels a bird covers grow with the square of its size: a gull covers far more than a finch at the same position
        expect(gull).toBeGreaterThan(2 * finch);
        expect(gull).toBeGreaterThan(1.5 * starling);
        expect(starling).toBeGreaterThan(finch);
        expect(swift).toBeGreaterThan(0.5 * finch); // smaller than a starling, long wings and all
        expect(swift).toBeLessThan(1.25 * starling);
        // predators: 3 and 2.5 times a starling, so about (2.5 / 3)² = 0.69 of the hunter's area for the harrier
        expect(hunter).toBeGreaterThan(5 * starling);
        expect(harrier).toBeLessThan(hunter);
        expect(harrier).toBeGreaterThan(0.5 * hunter);
        expect(harrier).toBeGreaterThan(4 * starling);
        // only the low two bits of anim_state name the species of a boid
        expect(Math.abs((await drawn(TYPE.BOID, 7)) - gull)).toBeLessThanOrEqual(0.1 * gull);
    });
});

// @spec NC-ZOO-VIEW-005, NC-ZOO-VIEW-018
test("species wing shapes: seen head-on, a swift's long wings span more than its 0.8 size alone would, a gull's wide wings more than its 1.5 size, a finch's short ones less", async () => {
    await withExhibit(async (x) => {
        const { show, empty } = await open(x);
        const width = async (anim: number) => {
            // flying toward the camera (sim −y is render +z), 5 m from the eye: the wings span the picture's width
            const m = diffMask(empty, await show([at(DYNAMIC, TYPE.BOID, { anim, vy: -3000, y: C.y - 5 * M })]));
            let [lo, hi] = [FRAME_W, 0];
            for (let i = 0; i < m.length; i++)
                if (m[i]) {
                    const px = i % FRAME_W;
                    [lo, hi] = [Math.min(lo, px), Math.max(hi, px)];
                }
            return hi - lo + 1;
        };
        const [starling, swift, finch, gull] = [await width(0), await width(1), await width(2), await width(3)];
        expect(starling).toBeGreaterThan(30);
        expect(swift / starling).toBeGreaterThan(0.95); // 0.8 × a span of 1.4 starling spans ≈ 1.1
        expect(gull / starling).toBeGreaterThan(1.5); // 1.5 × a span of 1.15 ≈ 1.7
        expect(finch / starling).toBeLessThan(0.8); // 0.7 × a span of 0.9 ≈ 0.6
    });
});

// @spec NC-ZOO-VIEW-017
test("a harrier is the hunter's darkest colour mixed half with grey, so it draws lighter than a hunter, and both draw darker than the flash", async () => {
    await withExhibit(async (x) => {
        const { show, empty } = await open(x);
        const hunter = await show([at(DYNAMIC, TYPE.PREDATOR, { anim: 0 })]);
        const harrier = await show([at(DYNAMIC, TYPE.PREDATOR, { anim: 1 })]);
        const flash = await show([at(DYNAMIC, TYPE.PREDATOR, { anim: 0, flags: ALIVE | HIT_FLASH })]);
        const core = diffMask(empty, harrier); // pixels the (smaller) harrier covers: the hunter covers them too
        expect(count(core)).toBeGreaterThan(200);
        const [h, r, f] = [measure(hunter, core), measure(harrier, core), measure(flash, core)];
        expect(r.luma).toBeGreaterThan(h.luma + 3);
        expect(f.luma).toBeGreaterThan(r.luma);
        expect(r.sat).toBeLessThan(h.sat); // greyed
    });
});

// @spec NC-ZOO-VIEW-018, NC-ZOO-VIEW-007
test("bug instances are drawn only for alive slots of type BUG, in any slot, each species with its own shape, and every bug is smaller than a bird", async () => {
    await withExhibit(async (x) => {
        const { show, empty } = await open(x);
        const NEAR = { y: C.y - 5 * M }; // 5 m from the eye, so that a paper bug of 12 cm covers a few pixels
        const bug = (species: number, extra: Partial<SynthSlot> = {}) => at(DYNAMIC, TYPE.BUG, { anim: species, vx: 500, ...NEAR, ...extra });
        const drawn = async (...slots: SynthSlot[]) => differing(empty, await show(slots), 8);
        const frames: Frame[] = [];
        for (const species of [0, 1, 2, 3]) {
            frames.push(await show([bug(species)]));
            expect(differing(empty, frames[species]!, 8), `bug species ${species}`).toBeGreaterThan(8);
        }
        for (let a = 0; a < 4; a++) for (let b = a + 1; b < 4; b++) expect(differing(frames[a]!, frames[b]!, 8), `bug species ${a} vs ${b}`).toBeGreaterThan(8);
        // dead, or of another type: not drawn by the bug set
        expect(await drawn(bug(0, { flags: 0 }))).toBeLessThanOrEqual(4);
        expect(await drawn(bug(0, { flags: HIT_FLASH }))).toBeLessThanOrEqual(4);
        expect(await drawn(bug(0, { type: 7 }))).toBeLessThanOrEqual(4);
        // the bug set covers every slot, the static region's too
        expect(await drawn(bug(0, { slot: STATIC }))).toBeGreaterThan(8);
        // a butterfly (the largest bug, 30 cm across) covers far less than a starling at the same place and distance
        const starling = await drawn(at(DYNAMIC, TYPE.BOID, NEAR));
        const butterfly = await drawn(bug(0));
        expect(butterfly).toBeLessThan(0.5 * starling);
        // the same type-2 slot is not a bird: it is not drawn at a bird's size
        expect(await drawn(bug(2))).toBeLessThan(0.25 * starling);
    });
});

// @spec NC-ZOO-VIEW-005, NC-ZOO-VIEW-017
test("a firefly's glow pulses at night, night × (0.5 + 0.5 sin(1.5 × time + 2π × hash01(slot)))^4, and is dark by day", async () => {
    await withExhibit(async (x) => {
        const { show } = await open(x);
        const firefly = at(DYNAMIC, TYPE.BUG, { anim: 2, y: C.y - 5 * M });
        const night = 396;
        // the earliest crest and trough of the pulse after the night has fallen
        let [peak, trough] = [night, night];
        for (let t = night; t < night + 4.5; t += 0.02) {
            if (fireflyPulse(t, DYNAMIC, 1) > fireflyPulse(peak, DYNAMIC, 1)) peak = t;
            if (fireflyPulse(t, DYNAMIC, 1) < fireflyPulse(trough, DYNAMIC, 1)) trough = t;
        }
        expect(fireflyPulse(peak, DYNAMIC, 1)).toBeGreaterThan(0.98);
        expect(fireflyPulse(trough, DYNAMIC, 1)).toBeLessThan(0.01);
        /** The brightest gain of any channel over the empty night sky, and the pixels that gained at least 60. */
        const glow = async (time: number) => {
            jumpTo(x, time);
            const dark = await show([]);
            const lit = await show([firefly]);
            let brightest = 0;
            for (let i = 0; i < lit.rgba.length; i += 4) for (let c = 0; c < 3; c++) brightest = Math.max(brightest, lit.rgba[i + c]! - dark.rgba[i + c]!);
            return { brightest, bright: count(diffMask(dark, lit, 60)) };
        };
        const [first, second] = peak < trough ? [peak, trough] : [trough, peak];
        const early = await glow(first);
        const late = await glow(second);
        const [crest, dim] = peak < trough ? [early, late] : [late, early];
        expect(crest.brightest).toBeGreaterThan(120);
        expect(crest.bright).toBeGreaterThanOrEqual(1);
        expect(dim.brightest).toBeLessThan(60); // between pulses the firefly is a dark speck on a dark sky
        expect(dim.bright).toBe(0);
        expect(fireflyPulse(first, DYNAMIC, 0)).toBe(0); // by day (night level 0) the pulse is nothing
    });
});

// @spec NC-ZOO-VIEW-017
test("a bird's emissive term is 0.3 × (1 + 0.6 × night) × (1 + 0.06 × beat): by night the same bird draws brighter with the night level at 1 than at 0, and brighter again on the beat", async () => {
    await withExhibit(async (x) => {
        const { slotCount } = await open(x);
        const state = x.world.resource(UploadState);
        const real = state.material!;
        let held: Partial<FrameValues> = {};
        // hold the night level and the beat the materials get while the sky stays as the clock has it
        state.material = { update: (values) => (Object.assign(values, held), real.update(values)) };
        jumpTo(x, 396); // the moon is the only light: the emissive term is most of what shows of a bird
        const none = table(slotCount, []);
        const flock = table(slotCount, [at(DYNAMIC, TYPE.BOID, { anim: 3, vx: 1300 })]);
        const sky = await showTables(x, none, none);
        const lit = async (hold: Partial<FrameValues>) => {
            held = hold;
            return showTables(x, flock, flock);
        };
        const [dim, glowing, beating] = [await lit({ night: 0, beat: 0 }), await lit({ night: 1, beat: 0 }), await lit({ night: 1, beat: 1 })];
        const mask = diffMask(sky, beating, 4);
        expect(count(mask)).toBeGreaterThan(15);
        const luminance = (f: Frame) => {
            let sum = 0;
            for (let i = 0; i < mask.length; i++) if (mask[i]) sum += 0.2126 * f.rgba[i * 4]! + 0.7152 * f.rgba[i * 4 + 1]! + 0.0722 * f.rgba[i * 4 + 2]!;
            return sum;
        };
        expect(luminance(glowing)).toBeGreaterThan(1.15 * luminance(dim)); // × 1.6 in the emissive term alone
        expect(luminance(beating)).toBeGreaterThan(1.03 * luminance(glowing)); // × 1.06 on the beat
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
test("positions interpolate in three dimensions along the cubic Hermite curve: between zero-velocity tables the path is a smoothstep from prev to curr, not the straight mix", async () => {
    await withExhibit(async (x) => {
        const { slotCount } = await open(x);
        const alpha = x.world.resource(UploadState).alpha;
        expect(alpha).toBeGreaterThan(0.3);
        expect(alpha).toBeLessThan(0.9);
        const bird = (p: { x: number; y: number; z: number }) => table(slotCount, [at(DYNAMIC, TYPE.BOID, p)]);
        const fresh = (p: { x: number; y: number; z: number }) => showTables(x, table(slotCount, []), bird(p)); // prev not ALIVE: drawn exactly at curr
        const p0 = { x: C.x - 3 * M, y: C.y + 1 * M, z: C.z - 2 * M };
        const p1 = { x: C.x + 2 * M, y: C.y - 1 * M, z: C.z + 1 * M };
        const along = (blend: (a: number, b: number) => number) => ({
            x: Math.round(blend(p0.x, p1.x)),
            y: Math.round(blend(p0.y, p1.y)),
            z: Math.round(blend(p0.z, p1.z)),
        });
        const smooth = along((a, b) => hermite(a, 0, b, 0, alpha));
        const straight = along((a, b) => a + (b - a) * alpha);
        expect(Math.abs(smooth.x - straight.x)).toBeGreaterThan(0.3 * M); // the two paths part by a few tenths of a metre
        const blended = await showTables(x, bird(p0), bird(p1));
        expect(differing(blended, await fresh(smooth))).toBeLessThanOrEqual(30);
        expect(differing(blended, await fresh(straight))).toBeGreaterThan(40);
        expect(differing(blended, await showTables(x, bird(p0), bird(p0)))).toBeGreaterThan(40);
        // altitude takes part: lowering prev.z by 6 m moves the interpolated bird by (1 - h00(alpha)) * 6 m
        const lowerPrev = await showTables(x, bird({ ...p0, z: p0.z - 6 * M }), bird(p1));
        expect(differing(blended, lowerPrev)).toBeGreaterThan(40);
    });
});

// @spec NC-ZOO-VIEW-005
test("the Hermite path leaves prev along the stored velocity and arrives along curr's, and the heading is mix(v_0, v_1, alpha): the velocities bend the path between two tables", async () => {
    await withExhibit(async (x) => {
        const { slotCount } = await open(x);
        const alpha = x.world.resource(UploadState).alpha;
        const flier = (p: { x: number; y: number; z: number }, vx: number) => table(slotCount, [at(DYNAMIC, TYPE.PREDATOR, { ...p, vx })]);
        const fresh = (p: { x: number; y: number; z: number }, vx: number) => showTables(x, table(slotCount, []), flier(p, vx));
        // the stored velocities (mm/s) are tangents of 50 µm per mm/s per tick; flying along x keeps the push fore-and-aft, so no roll
        const [v0, v1] = [7000, -7000];
        const [p0, p1] = [{ ...C, x: C.x - M }, { ...C, x: C.x + M }];
        const vmix = Math.round(v0 + (v1 - v0) * alpha);
        const at1 = (m0: number, m1: number) => ({ ...C, x: Math.round(hermite(p0.x, m0, p1.x, m1, alpha)) });
        const bent = at1(50 * v0, 50 * v1);
        const bare = at1(0, 0);
        expect(Math.abs(bent.x - bare.x)).toBeGreaterThan(50_000); // the tangents move the bird by several centimetres
        const blended = await showTables(x, flier(p0, v0), flier(p1, v1));
        const withTangents = differing(blended, await fresh(bent, vmix));
        const withoutTangents = differing(blended, await fresh(bare, vmix));
        expect(withTangents).toBeLessThanOrEqual(40);
        expect(withoutTangents).toBeGreaterThan(withTangents + 25);
    });
});

// @spec NC-ZOO-VIEW-005
test("birds bank into turns by atan(a_lat / 9.81) clamped to ±50°: right for a push to the right, left for a push to the left, level when the velocity does not change", async () => {
    await withExhibit(async (x) => {
        const { slotCount } = await open(x);
        const alpha = x.world.resource(UploadState).alpha;
        const bird = (vx: number, vy: number) => table(slotCount, [at(DYNAMIC, TYPE.PREDATOR, { vx, vy })]);
        const fresh = (vx: number, vy: number, pos: { x: number; y: number; z: number }) =>
            showTables(x, table(slotCount, []), table(slotCount, [at(DYNAMIC, TYPE.PREDATOR, { ...pos, vx, vy })]));
        // prev and curr at one place; the rendered position is that place plus the tangents' small share, which the unrolled comparator repeats
        const pose = async (vy0: number, vy1: number) => {
            const mix = Math.round(vy0 + (vy1 - vy0) * alpha);
            const where = { x: Math.round(hermite(C.x, 50 * 3000, C.x, 50 * 3000, alpha)), y: Math.round(hermite(C.y, 50 * vy0, C.y, 50 * vy1, alpha)), z: C.z };
            return {
                banked: await showTables(x, bird(3000, vy0), bird(3000, vy1)),
                level: await fresh(3000, mix, where),
            };
        };
        // flying east (+x), the right-hand side is sim −y: vy falling is a push to the right
        const right = await pose(0, -300); // 6 m/s²: a roll of 31°
        const left = await pose(0, 300);
        const straight = await pose(0, 0);
        expect(differing(right.banked, right.level)).toBeGreaterThan(40);
        expect(differing(left.banked, left.level)).toBeGreaterThan(40);
        expect(differing(straight.banked, straight.level)).toBeLessThanOrEqual(10);
        expect(differing(right.banked, left.banked)).toBeGreaterThan(60); // opposite rolls
        // the roll is clamped to 50°: two pushes of 60 and 15 m/s² (both beyond the 11.7 m/s² of 50°) with the same interpolated
        // velocity draw the same bird, which is not the level one
        const hard = [1500, -1500] as const;
        const gentle = [0, Math.round((hard[0] + (hard[1] - hard[0]) * alpha) / alpha)] as const;
        const [clampedA, clampedB] = [await pose(...hard), await pose(...gentle)];
        const rolled = differing(clampedA.banked, clampedA.level);
        expect(rolled).toBeGreaterThan(400); // a roll of 50° is a very different bird from a level one
        // the two differ only by the sub-pixel share of their tangents, a few percent of that
        expect(differing(clampedA.banked, clampedB.banked)).toBeLessThan(0.1 * rolled);
    });
});

// @spec NC-ZOO-VIEW-005
test("bugs head along their velocity in three dimensions and do not bank", async () => {
    await withExhibit(async (x) => {
        const { slotCount, empty } = await open(x);
        const alpha = x.world.resource(UploadState).alpha;
        const NEAR = { y: C.y - 6 * M };
        const bug = (vx: number, vy: number, vz = 0, extra: Partial<SynthSlot> = {}) =>
            table(slotCount, [at(DYNAMIC, TYPE.BUG, { anim: 0, vx, vy, vz, ...NEAR, ...extra })]);
        const fresh = (vx: number, vy: number, vz = 0, extra: Partial<SynthSlot> = {}) => showTables(x, table(slotCount, []), bug(vx, vy, vz, extra));
        // a sideways push between the two tables (a bird would roll into it) draws the bug of the mixed velocity, level, where the
        // Hermite curve puts it
        const turning = await showTables(x, bug(500, 0), bug(500, -400));
        const where = {
            x: Math.round(hermite(C.x, 50 * 500, C.x, 50 * 500, alpha)),
            y: Math.round(hermite(NEAR.y, 0, NEAR.y, 50 * -400, alpha)),
        };
        const level = await fresh(500, Math.round(-400 * alpha), 0, where);
        const size = differing(turning, empty, 24);
        expect(size).toBeGreaterThan(30);
        expect(differing(turning, level, 24)).toBeLessThan(0.1 * size); // a rolled butterfly would differ by about its own size
        // the heading follows the velocity: east, north (away from the viewer), up
        const [east, away, up, west] = [await fresh(500, 0), await fresh(0, 500), await fresh(0, 0, 500), await fresh(-500, 0)];
        expect(differing(east, away, 24)).toBeGreaterThan(30);
        expect(differing(east, up, 24)).toBeGreaterThan(30);
        expect(differing(away, up, 24)).toBeGreaterThan(30);
        expect(differing(east, west, 24)).toBeGreaterThan(30);
    });
});

// @spec NC-ZOO-VIEW-005
test("each species flaps at its own rate, whatever its speed: the same wing posture one period 2π / ω of its species later and the opposite posture half a period later (birds 7, 9, 10 and 4 rad/s, bugs 12, 25, 9 and 30 rad/s; a starling at twice the speed keeps its period a minute in)", async () => {
    await withExhibit(async (x) => {
        const { slotCount } = await open(x);
        x.world.resource(CameraView).rig = new StillRig(x.world.resource(CameraView).rig!.advance(0, 0, () => 0)); // only the wings move
        const none = table(slotCount, []);
        const silhouette = async (time: number, slot: SynthSlot) => {
            jumpTo(x, time);
            const sky = await showTables(x, none, none);
            const t = table(slotCount, [slot]);
            return diffMask(sky, await showTables(x, t, t), 24);
        };
        const apart = (a: Uint8Array, b: Uint8Array) => a.reduce((n, v, i) => n + (v !== b[i] ? 1 : 0), 0);
        /** The first time at or after `from` at which the wings are at the top of their flap, sin(ω × time + 2π × hash01(slot)) = 1. */
        const crest = (from: number, omega: number, slot: number) => {
            const offset = 2 * Math.PI * hash01(slot);
            const k = Math.ceil((omega * from + offset - Math.PI / 2) / (2 * Math.PI));
            return (Math.PI / 2 + 2 * Math.PI * k - offset) / omega;
        };
        let time = 1;
        const flapsAt = async (kind: number, species: number, omega: number, near: number, speed: number, label: string) => {
            // flying toward the camera, so that the wings fan out in the picture; a bug stands on the view axis, 2.3 m from the eye
            const slot = at(DYNAMIC, kind, { anim: species, y: C.y - near, z: C.z + (kind === TYPE.BUG ? 1.6 * M : 0), vy: -speed });
            const period = (2 * Math.PI) / omega;
            const top = crest(time, omega, DYNAMIC);
            const [start, half, full] = [await silhouette(top, slot), await silhouette(top + period / 2, slot), await silhouette(top + period, slot)];
            time = top + period + 0.1;
            const size = count(start);
            expect(size, label).toBeGreaterThan(20);
            const [samePhase, oppositePhase] = [apart(start, full), apart(start, half)];
            expect(samePhase, `${label}: a period later`).toBeLessThan(0.15 * size);
            expect(oppositePhase, `${label}: half a period later`).toBeGreaterThan(2 * samePhase + 4);
        };
        for (const [kind, rates, near, speed] of [
            [TYPE.BOID, [7, 9, 10, 4], 2 * M, 1300],
            [TYPE.BUG, [12, 25, 9, 30], 7.5 * M, 500],
        ] as const)
            for (const [species, omega] of rates.entries()) await flapsAt(kind, species, omega, near, speed, `kind ${kind} species ${species}`);
        // the phase depends on nothing but time and slot: a starling twice as fast, late in the session, keeps the period 2π / 7
        time = 60;
        await flapsAt(TYPE.BOID, 0, 7, 2 * M, 2600, "a starling at 2,600 mm/s, a minute in");
    });
}, 180_000); // 27 captures, each of its own frames and jump: a budget of its own

// @spec NC-ZOO-VIEW-005
test("a fresh spawn does not bank: with no prev there is no acceleration to read", async () => {
    await withExhibit(async (x) => {
        const { slotCount } = await open(x);
        const alive = (vy: number) => table(slotCount, [at(DYNAMIC, TYPE.PREDATOR, { vx: 3000, vy })]);
        const none = table(slotCount, []);
        // curr alone, with a sideways velocity: heading from it, roll zero, whatever the dead prev slot's stale velocity says
        const stale = table(slotCount, [at(DYNAMIC, TYPE.PREDATOR, { vx: -3000, vy: 2000, flags: 0 })]);
        expect(differing(await showTables(x, stale, alive(-300)), await showTables(x, none, alive(-300)))).toBeLessThanOrEqual(10);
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
