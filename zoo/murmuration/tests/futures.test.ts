import { describe, expect, test } from "bun:test";
import type { Lever, LeverRecord } from "../src/host/lever";
import { airPoint, clampAirPoint, type AirConsts } from "../src/plugin/airpoint";
import { FUTURES_MAX } from "../src/plugin/capacity";
import { FrameStats } from "../src/plugin/frame-stats";
import {
    entryRecord,
    FAMILY_ENTRIES,
    FAMILY_JOBS,
    GHOST_INSTANCES_MAX,
    H_AUDITION,
    H_FAN,
    N_START,
    PICK_RADIUS_PX,
    pickFuture,
    planFamily,
    poolSize,
    R_BUDGET_MS,
    rankFutures,
    TUNER_TOLERANCE,
    tuneN,
    withinBand,
    type FutureResult,
    type PoolRequest,
    type PoolSize,
} from "../src/plugin/futures";
import { CONSTS } from "../src/sim/consts";

const MiB = 1024 * 1024;
const M = 1_000_000; // one metre, in micrometres

describe("the fan's constants (zoo-design.md §8.10)", () => {
    // @spec NC-ZOO-VIEW-025, NC-ZOO-VIEW-029, NC-ZOO-VIEW-032, NC-ZOO-VIEW-035
    test("the ghost instance limit, the horizons, the tuner's budget and tolerance, its start, the pick radius and the family's size", () => {
        expect(GHOST_INSTANCES_MAX).toBe(1_048_576); // 2^20
        expect([H_FAN, H_AUDITION]).toEqual([60, 80]);
        expect(R_BUDGET_MS).toBe(400);
        expect(TUNER_TOLERANCE).toBe(0.9);
        expect(N_START).toBe(8);
        expect(PICK_RADIUS_PX).toBe(40);
        expect(FAMILY_ENTRIES).toBe(48);
        expect(FAMILY_JOBS).toBe(49); // the baseline and the 48 distinct entries
    });

    // @spec NC-ZOO-VIEW-014, NC-ZOO-VIEW-025, NC-ZOO-VIEW-029
    test("the most futures the query allows is the most jobs a refresh has: the baseline and the 48 entries, the incumbent being one of them", () => {
        expect(FUTURES_MAX).toBe(49);
        expect(FUTURES_MAX).toBe(FAMILY_JOBS);
        expect(FUTURES_MAX).toBe(FAMILY_ENTRIES + 1);
    });
});

// ---------------------------------------------------------------------------------------------------------------------
// NC-ZOO-VIEW-025: the fork pool's size
// ---------------------------------------------------------------------------------------------------------------------

/** A device with the WebGPU default limits (128 MiB storage binding, 256 MiB buffer) on a 16-thread CPU. */
const DEVICE = { maxStorageBufferBindingSize: 128 * MiB, maxBufferSize: 256 * MiB, hardwareConcurrency: 16 };
const request = (over: Partial<PoolRequest>): PoolRequest => ({ requested: 64, slotCount: 8192, ...DEVICE, ...over });
/** The pool of a load that fits at least two futures. */
const pool = (over: Partial<PoolRequest> = {}): PoolSize => {
    const got = poolSize(request(over));
    if (got === undefined) throw new Error(`no pool for ${JSON.stringify(over)}`);
    return got;
};

describe("poolSize: N_max, W and K (NC-ZOO-VIEW-025)", () => {
    // @spec NC-ZOO-VIEW-025
    test("the default load on a roomy device runs 49 futures on 14 workers of 4 instances each", () => {
        expect(pool()).toEqual({ nMax: 49, w: 14, k: 4 }); // 49 x 8,192 = 401,408 <= 2^20 instances, 24.5 MiB of ghosts
    });

    // @spec NC-ZOO-VIEW-025
    test("the request is clamped to 2..49 before any reduction", () => {
        expect(pool({ requested: 64 }).nMax).toBe(49);
        expect(pool({ requested: 51 }).nMax).toBe(49);
        expect(pool({ requested: 50 }).nMax).toBe(49);
        expect(pool({ requested: 49 }).nMax).toBe(49);
        expect(pool({ requested: 48 }).nMax).toBe(48);
        expect(pool({ requested: 8 })).toEqual({ nMax: 8, w: 8, k: 1 });
        expect(pool({ requested: 2 })).toEqual({ nMax: 2, w: 2, k: 1 });
        expect(pool({ requested: 1 }).nMax).toBe(2);
        expect(pool({ requested: 0 }).nMax).toBe(2);
        expect(pool({ requested: -7 }).nMax).toBe(2);
        expect(pool({ requested: 7.9 }).nMax).toBe(7); // whole futures
    });

    // @spec NC-ZOO-VIEW-025
    test("a request that is not a number takes the default, which the clamp makes 49", () => {
        expect(pool({ requested: Number.NaN }).nMax).toBe(49);
    });

    // @spec NC-ZOO-VIEW-025
    test("the 2^20 instance bound reduces the largest load to 16 futures: 65,536 slots against a 128 MiB binding limit", () => {
        // 16 x 65,536 = 2^20 instances is the last that fits; its 64 MiB of ghosts is well inside 128 MiB, so the instance bound is the one that binds
        expect(pool({ requested: 64, slotCount: 65536 })).toEqual({ nMax: 16, w: 14, k: 2 });
        expect(pool({ requested: 17, slotCount: 65536 }).nMax).toBe(16);
        expect(pool({ requested: 16, slotCount: 65536 }).nMax).toBe(16);
        expect(pool({ requested: 12, slotCount: 65536 }).nMax).toBe(12); // asking for fewer than the bound allows is honoured
    });

    // @spec NC-ZOO-VIEW-025
    test("N_max x slot_count <= 2^20 holds at its edges", () => {
        // 49 x 21,399 = 1,048,551 fits; 49 x 21,400 = 1,048,600 does not, and 48 x 21,400 = 1,027,200 does
        expect(pool({ slotCount: 21399 }).nMax).toBe(49);
        expect(pool({ slotCount: 21400 }).nMax).toBe(48);
        expect(pool({ slotCount: 32768 }).nMax).toBe(32);
        expect(pool({ slotCount: 40000 }).nMax).toBe(26);
        expect(pool({ slotCount: 128 }).nMax).toBe(49);
    });

    // @spec NC-ZOO-VIEW-025
    test("the instance bound alone caps the ghost buffer at 64 MiB, so no byte bound of its own is needed", () => {
        for (const slotCount of [1, 128, 1000, 8192, 21399, 21400, 32768, 40000, 65536, 262144, 524288]) {
            const got = poolSize(request({ slotCount, maxStorageBufferBindingSize: Infinity, maxBufferSize: Infinity }));
            expect(got, `${slotCount} slots`).toBeDefined();
            expect(got!.nMax * slotCount * 64, `${slotCount} slots`).toBeLessThanOrEqual(64 * MiB);
        }
    });

    // @spec NC-ZOO-VIEW-025
    test("the device's maxStorageBufferBindingSize bounds N_max x slot_count x 64 bytes", () => {
        const slotCount = 65536; // 4 MiB of ghosts per future
        expect(pool({ slotCount, maxStorageBufferBindingSize: 32 * MiB }).nMax).toBe(8); // 8 x 4 MiB = 32 MiB is within
        expect(pool({ slotCount, maxStorageBufferBindingSize: 32 * MiB - 1 }).nMax).toBe(7);
        expect(pool({ slotCount, maxStorageBufferBindingSize: 16 * MiB }).nMax).toBe(4);
        expect(pool({ slotCount: 128, maxStorageBufferBindingSize: 100_000 }).nMax).toBe(12); // 8,192 bytes per future: 12 x 8,192 = 98,304
    });

    // @spec NC-ZOO-VIEW-025
    test("the device's maxBufferSize bounds it too, and the smaller of the two limits counts", () => {
        const slotCount = 65536;
        expect(pool({ slotCount, maxBufferSize: 16 * MiB }).nMax).toBe(4);
        expect(pool({ slotCount, maxStorageBufferBindingSize: 16 * MiB, maxBufferSize: 64 * MiB }).nMax).toBe(4);
        expect(pool({ slotCount, maxStorageBufferBindingSize: 64 * MiB, maxBufferSize: 16 * MiB }).nMax).toBe(4);
    });

    // @spec NC-ZOO-VIEW-025
    test("a limit that is unlimited, or unknown, leaves the other bounds in force", () => {
        expect(pool({ maxStorageBufferBindingSize: Infinity, maxBufferSize: Infinity }).nMax).toBe(49);
        expect(pool({ maxStorageBufferBindingSize: Infinity, maxBufferSize: Infinity, slotCount: 65536 }).nMax).toBe(16);
        const unknown = Number.NaN;
        expect(pool({ maxStorageBufferBindingSize: unknown, maxBufferSize: unknown, slotCount: 65536 }).nMax).toBe(16);
        expect(pool({ maxStorageBufferBindingSize: unknown, maxBufferSize: 16 * MiB, slotCount: 65536 }).nMax).toBe(4); // the known limit still counts
        expect(pool({ maxStorageBufferBindingSize: 16 * MiB, maxBufferSize: unknown, slotCount: 65536 }).nMax).toBe(4);
    });

    // @spec NC-ZOO-VIEW-025
    test("when even two futures do not fit there is no pool", () => {
        expect(poolSize(request({ slotCount: 600_000 }))).toBeUndefined(); // 2 x 600,000 > 2^20 instances
        expect(poolSize(request({ requested: 2, slotCount: 600_000 }))).toBeUndefined();
        expect(poolSize(request({ slotCount: 65536, maxStorageBufferBindingSize: 1 * MiB }))).toBeUndefined(); // two futures' 8 MiB do not fit 1 MiB
        expect(poolSize(request({ slotCount: 65536, maxBufferSize: 1 * MiB }))).toBeUndefined();
    });

    // @spec NC-ZOO-VIEW-025
    test("two futures are a pool right up to the edge of every bound", () => {
        expect(pool({ slotCount: 524288 })).toEqual({ nMax: 2, w: 2, k: 1 }); // 2 x 524,288 = 2^20 instances
        expect(poolSize(request({ slotCount: 524289 }))).toBeUndefined();
        expect(pool({ slotCount: 65536, maxStorageBufferBindingSize: 8 * MiB })).toEqual({ nMax: 2, w: 2, k: 1 }); // 2 x 4 MiB
        expect(poolSize(request({ slotCount: 65536, maxStorageBufferBindingSize: 8 * MiB - 1 }))).toBeUndefined();
        expect(pool({ slotCount: 65536, maxBufferSize: 8 * MiB })).toEqual({ nMax: 2, w: 2, k: 1 });
        expect(poolSize(request({ slotCount: 65536, maxBufferSize: 8 * MiB - 1 }))).toBeUndefined();
    });

    // @spec NC-ZOO-VIEW-025
    test("W is the hardware concurrency less two, within 1..14; 1 when it is not an integer of at least 1", () => {
        const w = (hardwareConcurrency: number | undefined) => pool({ hardwareConcurrency }).w;
        expect([64, 24, 17, 16].map(w)).toEqual([14, 14, 14, 14]);
        expect([15, 12, 8, 4, 3].map(w)).toEqual([13, 10, 6, 2, 1]);
        expect([2, 1].map(w)).toEqual([1, 1]); // clamped up from 0 and -1
        expect([0, -3, 4.5, Number.NaN, Infinity, undefined].map(w)).toEqual([1, 1, 1, 1, 1, 1]);
    });

    // @spec NC-ZOO-VIEW-025
    test("W is then limited to N_max, and K = ceil(N_max / W) instances serve a worker", () => {
        expect(pool({ requested: 5 })).toEqual({ nMax: 5, w: 5, k: 1 });
        expect(pool({ requested: 2 })).toEqual({ nMax: 2, w: 2, k: 1 });
        expect(pool({ hardwareConcurrency: 4 })).toEqual({ nMax: 49, w: 2, k: 25 });
        expect(pool({ hardwareConcurrency: undefined })).toEqual({ nMax: 49, w: 1, k: 49 });
        expect(pool({ requested: 28 })).toEqual({ nMax: 28, w: 14, k: 2 });
        expect(pool({ requested: 29 })).toEqual({ nMax: 29, w: 14, k: 3 });
        expect(pool({ requested: 15 })).toEqual({ nMax: 15, w: 14, k: 2 });
        expect(pool({ requested: 48 })).toEqual({ nMax: 48, w: 14, k: 4 });
        expect(pool({ requested: 49 })).toEqual({ nMax: 49, w: 14, k: 4 });
    });

    // @spec NC-ZOO-VIEW-025
    test("for any request the pool fits and is the largest that does, its workers cover N_max instances, and a load that fits no two futures has no pool", () => {
        const slotCounts = [128, 1000, 8192, 21399, 21400, 32768, 40000, 65536, 524288, 524289];
        const bindings = [1 * MiB, 4 * MiB, 8 * MiB, 16 * MiB, 32 * MiB, 128 * MiB, Infinity];
        const buffers = [8 * MiB, 64 * MiB, 256 * MiB, Infinity];
        for (const slotCount of slotCounts) {
            for (const binding of bindings) {
                for (const buffer of buffers) {
                    for (const requested of [1, 2, 3, 7, 16, 17, 32, 48, 49, 50, 64, 1000]) {
                        for (const hardwareConcurrency of [undefined, 1, 4, 16, 64]) {
                            const got = poolSize({ requested, slotCount, maxStorageBufferBindingSize: binding, maxBufferSize: buffer, hardwareConcurrency });
                            const label = `${requested} futures, ${slotCount} slots, binding ${binding}, buffer ${buffer}, ${hardwareConcurrency} cores`;
                            // the largest n in 2..min(requested, 49) that fits, if any: found by search upward, not by reducing downward
                            const room = Math.min(binding, buffer);
                            let want: number | undefined;
                            for (let n = 2; n <= Math.max(2, Math.min(49, requested)); n++) if (n * slotCount * 64 <= room && n * slotCount <= 2 ** 20) want = n;
                            expect(got?.nMax, label).toBe(want);
                            if (got === undefined) continue;
                            expect(got.w, label).toBeGreaterThanOrEqual(1);
                            expect(got.w, label).toBeLessThanOrEqual(Math.min(14, got.nMax));
                            expect(got.k * got.w, label).toBeGreaterThanOrEqual(got.nMax);
                            expect((got.k - 1) * got.w, label).toBeLessThan(got.nMax);
                            expect(got.nMax * slotCount * 64, label).toBeLessThanOrEqual(64 * MiB);
                        }
                    }
                }
            }
        }
    });
});

// ---------------------------------------------------------------------------------------------------------------------
// NC-ZOO-VIEW-029: the family of levers
// ---------------------------------------------------------------------------------------------------------------------

const G = { x: 1_000_000, y: -2_000_000, z: 6_000_000 }; // an air point, 1.0 m, -2.0 m east and north of the summit's axis at 6.0 m
const CENTROID = { x: -3_000_000, y: 4_000_000, z: 7_000_000 }; // the flock's centroid
const SLOT = 100; // the lowest dead slot
const flat = () => 0; // a ground at altitude zero everywhere

/** The record of a hunter `SPAWN`: everything but the position and the velocity is fixed by the family. */
const hunter = (x: number, y: number, z: number, vx: number, vy: number, vz: number, slot = SLOT): LeverRecord => ({
    kind: 1, // SPAWN
    domain: slot,
    target: slot,
    player: 1,
    x, y, z, vx, vy, vz,
    amount: 1, // health
    entityType: 1, // PREDATOR
    anim: 0, // hunter
});

describe("clampAirPoint: the clamp the air point and the family share (NC-ZOO-VIEW-008)", () => {
    const reach = CONSTS.W - M; // W - 1 m
    const ceiling = CONSTS.Z_MAX - M; // Z_MAX - 1 m
    const AIR: AirConsts = { W: CONSTS.W, Z_MAX: CONSTS.Z_MAX, Z_AIR: CONSTS.Z_AIR };

    // @spec NC-ZOO-VIEW-008
    test("a point inside the clamps is returned as it is, the edges included", () => {
        expect(clampAirPoint({ x: 123, y: -456, z: 7_000_000 }, flat, CONSTS)).toEqual({ x: 123, y: -456, z: 7_000_000 });
        expect(clampAirPoint({ x: reach, y: -reach, z: ceiling }, flat, CONSTS)).toEqual({ x: reach, y: -reach, z: ceiling });
        expect(clampAirPoint({ x: 0, y: 0, z: M }, flat, CONSTS)).toEqual({ x: 0, y: 0, z: M });
    });

    // @spec NC-ZOO-VIEW-008
    test("each horizontal component is clamped to [-W + 1 m, W - 1 m]", () => {
        const at = (x: number, y: number) => clampAirPoint({ x, y, z: 5_000_000 }, flat, CONSTS);
        expect(at(reach + 1, 0).x).toBe(reach);
        expect(at(-reach - 1, 0).x).toBe(-reach);
        expect(at(0, reach + 1).y).toBe(reach);
        expect(at(0, -reach - 1).y).toBe(-reach);
        expect(at(2 * CONSTS.W, -2 * CONSTS.W)).toEqual({ x: reach, y: -reach, z: 5_000_000 });
    });

    // @spec NC-ZOO-VIEW-008
    test("the altitude is clamped to [groundZ(x, y) + 1 m, Z_MAX - 1 m], the ground asked once, at the clamped x and y", () => {
        const asked: [number, number][] = [];
        const plateau = (x: number, y: number) => {
            asked.push([x, y]);
            return x > 2_000_000 ? 3_000_000 : 0; // 3 m of plateau east of x = 2 m
        };
        expect(clampAirPoint({ x: 2_500_000, y: 0, z: 0 }, plateau, CONSTS).z).toBe(4_000_000); // 3 m and 1 m
        expect(clampAirPoint({ x: -2_500_000, y: 0, z: 0 }, plateau, CONSTS).z).toBe(M); // off the plateau: 0 m and 1 m
        expect(clampAirPoint({ x: 0, y: 0, z: 17_500_000 }, flat, CONSTS).z).toBe(ceiling);
        asked.length = 0;
        const r = clampAirPoint({ x: 3 * CONSTS.W, y: -3 * CONSTS.W, z: 5_000_000 }, plateau, CONSTS);
        expect(asked).toEqual([[reach, -reach]]);
        expect(r).toEqual({ x: reach, y: -reach, z: 5_000_000 });
    });

    // @spec NC-ZOO-VIEW-008
    test("a negative zero becomes a zero", () => {
        const r = clampAirPoint({ x: -0, y: -0, z: 5_000_000 }, flat, CONSTS);
        expect(Object.is(r.x, 0) && Object.is(r.y, 0)).toBe(true);
    });

    // @spec NC-ZOO-VIEW-008
    test("it clamps to the constants it is given, not to a fixed world", () => {
        const small = { W: 10_000_000, Z_MAX: 8_000_000 };
        expect(clampAirPoint({ x: 20_000_000, y: -20_000_000, z: 20_000_000 }, flat, small)).toEqual({ x: 9_000_000, y: -9_000_000, z: 7_000_000 });
    });

    // @spec NC-ZOO-VIEW-008
    test("airPoint applies it: its result is a fixed point of the clamp, and a ray that leaves the world lands where the clamp puts the point it truncated", () => {
        let seed = 11;
        const random = () => ((seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 2 ** 32) * 2 - 1;
        for (let i = 0; i < 300; i++) {
            const dir: [number, number, number] = [random(), random(), random() - 0.2];
            const length = Math.hypot(...dir);
            if (length < 0.1) continue;
            const g = airPoint({ origin: [0, 5.394304, 0], dir: [dir[0] / length, dir[1] / length, dir[2] / length] }, flat, AIR);
            expect(clampAirPoint(g, flat, CONSTS), `ray ${i}`).toEqual(g);
        }
        // 30 m due east at 5 m is the micrometre point (30,000,000, 0, 5,000,000), beyond the east wall
        expect(airPoint({ origin: [0, 5, 0], dir: [1, 0, 0] }, flat, AIR)).toEqual(clampAirPoint({ x: 30_000_000, y: 0, z: 5_000_000 }, flat, CONSTS));
        // and 30 m due north at 0.2 m is (0, 30,000,000, 200,000): beyond the north wall and under the floor
        expect(airPoint({ origin: [0, 0.2, 0], dir: [0, 0, -1] }, flat, AIR)).toEqual(clampAirPoint({ x: 0, y: 30_000_000, z: 200_000 }, flat, CONSTS));
    });
});

describe("entryRecord: the hunter SPAWN of one entry (NC-ZOO-VIEW-029)", () => {
    // Hand-computed for G, CENTROID and SLOT (r = 1.5 m = 1,500,000 um), the angle a_i = 2 pi (i mod 8) / 8 + pi ((i div 8) mod 2) / 8
    // and the speed 1500 + 500 ((i div 16) mod 3) mm/s; offsets and velocities carried to 60 digits and rounded half up:
    //   entry 0:  i mod 8 = 0, (0 div 8) mod 2 = 0   -> 0 deg     offset (1,500,000.000, 0.000)                speed 1500
    //   entry 1:  i mod 8 = 1, (1 div 8) mod 2 = 0   -> 45 deg    offset (1,060,660.172, 1,060,660.172)        speed 1500
    //   entry 8:  i mod 8 = 0, (8 div 8) mod 2 = 1   -> 22.5 deg  offset (1,385,819.299, 574,025.149)          speed 1500
    //   entry 16: i mod 8 = 0, (16 div 8) mod 2 = 0  -> 0 deg     offset (1,500,000.000, 0.000)                speed 2000 (16 div 16 = 1)
    //   entry 47: i mod 8 = 7, (47 div 8) mod 2 = 1  -> 337.5 deg offset (1,385,819.299, -574,025.149)         speed 2500 (47 div 16 = 2)
    // and the velocity is the speed along (CENTROID - point) / |CENTROID - point|.
    const HAND: { i: number; point: [number, number, number]; v: [number, number, number] }[] = [
        { i: 0, point: [2_500_000, -2_000_000, 6_000_000], v: [-1006, 1097, 183] }, // d = (-5.5, 6, 1) m, |d| = 8.2006 m
        { i: 1, point: [2_060_660, -939_340, 6_000_000], v: [-1063, 1037, 210] }, // 1,000,000 + 1,060,660.17 and -2,000,000 + 1,060,660.17
        { i: 8, point: [2_385_819, -1_425_975, 6_000_000], v: [-1048, 1056, 195] }, // -1,425,974.85 rounds to -1,425,975
        { i: 16, point: [2_500_000, -2_000_000, 6_000_000], v: [-1341, 1463, 244] },
        { i: 47, point: [2_385_819, -2_574_025, 6_000_000], v: [-1573, 1921, 292] }, // -2,574,025.15 rounds to -2,574,025
    ];

    for (const { i, point, v } of HAND) {
        // @spec NC-ZOO-VIEW-029
        test(`entry ${i} is a hunter SPAWN at ${point[0]}, ${point[1]}, ${point[2]} um moving at ${v.join(", ")} mm/s`, () => {
            expect(entryRecord(i, G, CENTROID, SLOT, flat)).toEqual(hunter(...point, ...v));
        });
    }

    // @spec NC-ZOO-VIEW-029
    test("entries 0, 16 and 32 stand at one point and fly at 1500, 2000 and 2500 mm/s toward the centroid (a 3-4-5 triangle)", () => {
        const c = { x: 2_500_000 + 3_000_000, y: -2_000_000 + 4_000_000, z: 6_000_000 }; // 3 m east and 4 m north of entry 0's point
        const at = (i: number) => entryRecord(i, G, c, SLOT, flat);
        expect([at(0), at(16), at(32)]).toEqual([
            hunter(2_500_000, -2_000_000, 6_000_000, 900, 1200, 0),
            hunter(2_500_000, -2_000_000, 6_000_000, 1200, 1600, 0),
            hunter(2_500_000, -2_000_000, 6_000_000, 1500, 2000, 0),
        ]);
    });

    // @spec NC-ZOO-VIEW-029
    test("the speed steps by sixteens (1500, 2000, 2500), the direction by eighths of a turn, then by the half steps between", () => {
        // reference: the angle in degrees, the speed from a table, the rounding as floor(x + 1/2), the direction normalised by Math.hypot
        const up = (v: number) => Math.floor(v + 0.5) + 0;
        const reference = (i: number, g: typeof G, c: typeof CENTROID, slot: number): LeverRecord => {
            const rad = ((45 * (i % 8) + 22.5 * (Math.floor(i / 8) % 2)) * Math.PI) / 180;
            const speed = [1500, 2000, 2500][Math.floor(i / 16)]!;
            const x = up(g.x + 1_500_000 * Math.cos(rad));
            const y = up(g.y + 1_500_000 * Math.sin(rad));
            const [dx, dy, dz] = [c.x - x, c.y - y, c.z - g.z];
            const length = Math.hypot(dx, dy, dz);
            return hunter(x, y, g.z, up((speed * dx) / length), up((speed * dy) / length), up((speed * dz) / length), slot);
        };
        const cases = [
            { g: G, c: CENTROID, slot: SLOT },
            { g: { x: -7_500_000, y: 3_300_000, z: 9_000_000 }, c: { x: 2_000_000, y: -1_000_000, z: 5_000_000 }, slot: 8191 },
        ];
        for (const { g, c, slot } of cases) {
            for (let i = 0; i < 48; i++) expect(entryRecord(i, g, c, slot, flat), `entry ${i}`).toEqual(reference(i, g, c, slot));
        }
    });

    // @spec NC-ZOO-VIEW-029
    test("every entry is a hunter SPAWN for player 1 with health 1 and the dead slot as both domain and target", () => {
        for (let i = 0; i < 48; i++) {
            const r = entryRecord(i, G, CENTROID, 4242, flat);
            expect([r.kind, r.domain, r.target, r.player, r.amount, r.entityType, r.anim], `entry ${i}`).toEqual([1, 4242, 4242, 1, 1, 1, 0]);
        }
    });

    // @spec NC-ZOO-VIEW-029
    test("the point lies 1.5 m from the air point in the horizontal plane (to the micrometre) and at its altitude", () => {
        for (let i = 0; i < 48; i++) {
            const r = entryRecord(i, G, CENTROID, SLOT, flat);
            // rounding each of x and y to the nearest micrometre moves the point by at most sqrt(2)/2 um
            expect(Math.abs(Math.hypot(r.x - G.x, r.y - G.y) - 1_500_000), `entry ${i}`).toBeLessThanOrEqual(0.71);
            expect(r.z).toBe(G.z);
        }
    });

    // @spec NC-ZOO-VIEW-029
    test("the velocity has the entry's speed within the rounding of its three components and points at the centroid", () => {
        for (let i = 0; i < 48; i++) {
            const r = entryRecord(i, G, CENTROID, SLOT, flat);
            const speed = 1500 + 500 * Math.floor(i / 16);
            const v = Math.hypot(r.vx, r.vy, r.vz);
            expect(Math.abs(v - speed), `entry ${i}`).toBeLessThanOrEqual(0.87); // each component is off by at most 1/2: sqrt(3)/2 in all
            const [dx, dy, dz] = [CENTROID.x - r.x, CENTROID.y - r.y, CENTROID.z - r.z];
            const length = Math.hypot(dx, dy, dz);
            expect(r.vx / v, `entry ${i}`).toBeCloseTo(dx / length, 2);
            expect(r.vy / v, `entry ${i}`).toBeCloseTo(dy / length, 2);
            expect(r.vz / v, `entry ${i}`).toBeCloseTo(dz / length, 2);
        }
    });

    // @spec NC-ZOO-VIEW-029
    test("when the point is the centroid the hunter flies straight up at the entry's speed", () => {
        const at = { x: 2_500_000, y: -2_000_000, z: 6_000_000 }; // entry 0, 16 and 32's point for G
        for (const [i, speed] of [[0, 1500], [16, 2000], [32, 2500]] as const) {
            const r = entryRecord(i, G, at, SLOT, flat);
            expect([r.vx, r.vy, r.vz], `entry ${i}`).toEqual([0, 0, speed]);
            expect(Object.is(r.vx, 0) && Object.is(r.vy, 0), `entry ${i}: zeros, not negative zeros`).toBe(true);
        }
    });

    // @spec NC-ZOO-VIEW-029
    test("a component that rounds to zero is a zero, never a negative zero", () => {
        const g = { x: 0, y: 0, z: 5_000_000 };
        // 270 degrees: cos is -1.8e-16, so the x offset is -2.8e-10 um, which rounds to -0 unless it is normalised; 90 degrees likewise at +
        for (const i of [2, 6]) {
            const r = entryRecord(i, g, CENTROID, SLOT, flat);
            expect(Object.is(r.x, 0), `entry ${i}`).toBe(true);
            expect(r.y, `entry ${i}`).toBe(i === 2 ? 1_500_000 : -1_500_000);
        }
        // a velocity of -0.00015 mm/s along x rounds to -0
        const r = entryRecord(0, G, { x: 2_499_999, y: -2_000_000, z: 16_000_000 }, SLOT, flat);
        expect([r.vx, r.vy, r.vz]).toEqual([0, 0, 1500]);
        expect(Object.is(r.vx, 0)).toBe(true);
    });

    // @spec NC-ZOO-VIEW-029
    test("each velocity component stays within [-7200, 7200] mm/s", () => {
        expect(CONSTS.VEL_LIMIT).toBe(7200);
        for (let i = 0; i < 48; i++) {
            const r = entryRecord(i, G, { x: -CONSTS.W, y: CONSTS.W, z: CONSTS.Z_MAX }, SLOT, flat);
            for (const v of [r.vx, r.vy, r.vz]) expect(Math.abs(v), `entry ${i}`).toBeLessThanOrEqual(CONSTS.VEL_LIMIT);
        }
    });

    describe("the point is clamped as the air point is (NC-ZOO-VIEW-008)", () => {
        const AIR: AirConsts = { W: CONSTS.W, Z_MAX: CONSTS.Z_MAX, Z_AIR: CONSTS.Z_AIR };
        const at = (i: number, g: { x: number; y: number; z: number }, groundZ: (x: number, y: number) => number = flat) =>
            entryRecord(i, g, CENTROID, SLOT, groundZ);

        // @spec NC-ZOO-VIEW-029, NC-ZOO-VIEW-008
        test("horizontally to [-W + 1 m, W - 1 m] on both axes: the points an air point's own clamp produces", () => {
            const east = airPoint({ origin: [0, 5, 0], dir: [1, 0, 0] }, flat, AIR);
            const west = airPoint({ origin: [0, 5, 0], dir: [-1, 0, 0] }, flat, AIR);
            const north = airPoint({ origin: [0, 5, 0], dir: [0, 0, -1] }, flat, AIR); // render -z is world +y
            const south = airPoint({ origin: [0, 5, 0], dir: [0, 0, 1] }, flat, AIR);
            expect([east.x, west.x, north.y, south.y]).toEqual([CONSTS.W - M, -(CONSTS.W - M), CONSTS.W - M, -(CONSTS.W - M)]);
            // entry 0 points east (0 deg), 2 north (90), 4 west (180), 6 south (270)
            expect(at(0, east).x).toBe(east.x);
            expect(at(4, west).x).toBe(west.x);
            expect(at(2, north).y).toBe(north.y);
            expect(at(6, south).y).toBe(south.y);
            // the other way, into the world, the offset is whole: 1.5 m inside the wall
            expect(at(4, east).x).toBe(east.x - 1_500_000);
            expect(at(0, west).x).toBe(west.x + 1_500_000);
            expect(at(6, north).y).toBe(north.y - 1_500_000);
            expect(at(2, south).y).toBe(south.y + 1_500_000);
        });

        // @spec NC-ZOO-VIEW-029, NC-ZOO-VIEW-008
        test("vertically to [ground + 1 m, Z_MAX - 1 m]: 1 m above flat ground and 1 m under the ceiling, as the air point has them", () => {
            const low = airPoint({ origin: [0, 0.2, 0], dir: [0, 0, -1] }, flat, AIR);
            const high = airPoint({ origin: [0, 17.5, 0], dir: [0, 0, -1] }, flat, AIR);
            expect([low.z, high.z]).toEqual([M, CONSTS.Z_MAX - M]);
            expect(at(0, { x: 0, y: 0, z: 200_000 }).z).toBe(low.z);
            expect(at(0, { x: 0, y: 0, z: 17_500_000 }).z).toBe(high.z);
            expect(at(0, { x: 0, y: 0, z: 5_000_000 }).z).toBe(5_000_000); // inside: untouched
        });

        // @spec NC-ZOO-VIEW-029
        test("the floor is the ground under the entry's own point, not under the air point", () => {
            const hill = (x: number, _y: number) => (x > 2_000_000 ? 3_000_000 : 0); // a plateau east of x = 2 m
            const g = { x: 1_000_000, y: 0, z: 1_000_000 };
            expect(at(0, g, hill).z).toBe(4_000_000); // 1.5 m east is on the plateau: 3 m + 1 m
            expect(at(4, g, hill).z).toBe(1_000_000); // 1.5 m west is off it: g's altitude already clears 0 m + 1 m
        });

        // @spec NC-ZOO-VIEW-029
        test("the ground is asked for at the clamped horizontal position, once the walls have had their say", () => {
            const asked: [number, number][] = [];
            const east = { x: CONSTS.W - M, y: 0, z: 5_000_000 };
            const r = at(0, east, (x, y) => {
                asked.push([x, y]);
                return 0;
            });
            expect(r.x).toBe(east.x);
            expect(asked).toEqual([[east.x, 0]]);
        });
    });

    // @spec NC-ZOO-VIEW-029
    test("an entry outside 0..47 is a caller error", () => {
        for (const i of [-1, 48, 100, 1.5, Number.NaN]) expect(() => entryRecord(i, G, CENTROID, SLOT, flat), String(i)).toThrow(RangeError);
    });
});

describe("planFamily: the jobs of a refresh (NC-ZOO-VIEW-029)", () => {
    const plan = (n: number, incumbent?: number, over: Partial<Parameters<typeof planFamily>[0]> = {}): Lever[] =>
        planFamily({ n, g: G, c: CENTROID, d: SLOT, groundZ: flat, incumbent, ...over });
    const entries = (levers: Lever[]) => levers.map((l) => l.entry);
    const upTo = (a: number, b: number) => Array.from({ length: b - a }, (_, k) => a + k); // a, a+1, ... b-1

    // @spec NC-ZOO-VIEW-029
    test("job 0 is the baseline: no entry and no record", () => {
        const baseline = plan(3, 4)[0]!;
        expect(baseline).toEqual({ entry: undefined, record: undefined });
        expect(baseline.entry).toBeUndefined();
        expect(baseline.record).toBeUndefined();
    });

    // @spec NC-ZOO-VIEW-029
    test("with no incumbent job 1 is the first entry and the rest follow in index order", () => {
        expect(entries(plan(2))).toEqual([undefined, 0]);
        expect(entries(plan(10))).toEqual([undefined, ...upTo(0, 9)]);
        expect(entries(plan(10, undefined))).toEqual([undefined, ...upTo(0, 9)]);
    });

    // @spec NC-ZOO-VIEW-029
    test("the incumbent is job 1 and the remaining jobs are the entries in index order skipping it", () => {
        expect(entries(plan(8, 5))).toEqual([undefined, 5, 0, 1, 2, 3, 4, 6]);
        expect(entries(plan(4, 0))).toEqual([undefined, 0, 1, 2]); // the first entry as incumbent is not planned twice
        expect(entries(plan(5, 47))).toEqual([undefined, 47, 0, 1, 2]);
        expect(entries(plan(3, 1))).toEqual([undefined, 1, 0]);
        expect(entries(plan(2, 30))).toEqual([undefined, 30]);
    });

    // @spec NC-ZOO-VIEW-029
    test("the planned entries are distinct, and the largest plan carries every entry once", () => {
        for (const incumbent of [undefined, 0, 1, 17, 46, 47]) {
            const all = plan(FAMILY_JOBS, incumbent);
            expect(all).toHaveLength(49);
            const e = entries(all).slice(1) as number[];
            expect(new Set(e).size, `incumbent ${incumbent}`).toBe(48);
            expect([...e].sort((a, b) => a - b)).toEqual(upTo(0, 48));
            expect(e[0]).toBe(incumbent ?? 0);
        }
    });

    // @spec NC-ZOO-VIEW-029
    test("every plan of N futures has N jobs for 2 <= N <= 49, the baseline first, then the incumbent or the first entry, then the rest ascending", () => {
        for (let n = 2; n <= FAMILY_JOBS; n++) {
            for (const incumbent of [undefined, 0, 5, 23, 47]) {
                const e = entries(plan(n, incumbent));
                const label = `n ${n} incumbent ${incumbent}`;
                expect(e, label).toHaveLength(n);
                expect(e[0], label).toBeUndefined();
                expect(e[1], label).toBe(incumbent ?? 0);
                const rest = e.slice(2) as number[];
                expect(rest, label).toEqual([...rest].sort((a, b) => a - b));
                expect(rest.includes(incumbent ?? 0), label).toBe(false);
            }
        }
    });

    // @spec NC-ZOO-VIEW-029
    test("every entry's record is the entry's hunter SPAWN for the refresh's own air point, centroid and slot", () => {
        const g2 = { x: -4_000_000, y: 2_500_000, z: 9_500_000 };
        const c2 = { x: 500_000, y: -700_000, z: 6_000_000 };
        const levers = plan(12, 3, { g: g2, c: c2, d: 77 });
        for (const lever of levers.slice(1)) {
            expect(lever.record, `entry ${lever.entry}`).toEqual(entryRecord(lever.entry!, g2, c2, 77, flat));
        }
        expect(levers[1]!.record).toEqual(entryRecord(3, g2, c2, 77, flat)); // the incumbent is re-planned with this refresh's d, g and c
        expect(levers[1]!.record).not.toEqual(entryRecord(3, G, CENTROID, SLOT, flat));
    });

    // @spec NC-ZOO-VIEW-029
    test("the plan asks the ground of the module for every entry's floor", () => {
        const hill = () => 5_000_000; // a floor at 6 m everywhere
        const levers = plan(6, undefined, { groundZ: hill });
        for (const lever of levers.slice(1)) expect(lever.record!.z).toBe(6_000_000); // G's 6.0 m is exactly the floor
        const higher = plan(6, undefined, { groundZ: () => 6_500_000 });
        for (const lever of higher.slice(1)) expect(lever.record!.z).toBe(7_500_000);
    });

    // @spec NC-ZOO-VIEW-029
    test("the largest plan, 49 jobs, is the baseline, the incumbent, then every other entry in index order", () => {
        expect(entries(plan(49, 12)).slice(1)).toEqual([12, ...upTo(0, 12), ...upTo(13, 48)]);
        expect(entries(plan(49)).slice(1)).toEqual(upTo(0, 48));
    });

    // @spec NC-ZOO-VIEW-029
    test("N below 2 or above 49, or not a whole number, and an incumbent that is not an entry are caller errors", () => {
        for (const n of [1, 0, -3, 2.5, Number.NaN, 50, 64, 1000, Infinity]) expect(() => plan(n), `n ${n}`).toThrow(RangeError);
        for (const incumbent of [-1, 48, 1.5, Number.NaN]) expect(() => plan(5, incumbent), `incumbent ${incumbent}`).toThrow(RangeError);
    });
});

// ---------------------------------------------------------------------------------------------------------------------
// NC-ZOO-VIEW-030: score, ranking, best, fate and hero path
// ---------------------------------------------------------------------------------------------------------------------

/** Hero alive flags at the fork tick and after each of `horizon` ticks: alive for the first `until` entries, dead after. */
const flags = (until: number, horizon = 6) => Array.from({ length: horizon + 1 }, (_, p) => (p < until ? 1 : 0));
const result = (id: number, differing: number, over: Partial<FutureResult> = {}): FutureResult => ({
    id,
    entry: id === 0 ? undefined : id - 1,
    differing,
    alive: 200,
    rejected: 0,
    heroFlags: flags(7),
    ...over,
});

describe("rankFutures (NC-ZOO-VIEW-030)", () => {
    // @spec NC-ZOO-VIEW-030
    test("futures are ranked by differing, the highest first, ties in job order, whatever order the replies arrived in", () => {
        const sorted = [result(0, 0), result(1, 40), result(2, 90), result(3, 90), result(4, 12), result(5, 40)];
        const arrived = [sorted[3]!, sorted[0]!, sorted[5]!, sorted[1]!, sorted[4]!, sorted[2]!];
        for (const input of [sorted, arrived, [...sorted].reverse()]) {
            const ranked = rankFutures(input);
            expect(ranked.order).toEqual([2, 3, 1, 5, 4, 0]);
            expect(ranked.scoreOf(3)).toBe(90);
            expect(ranked.scoreOf(1)).toBe(40);
            expect(ranked.scoreOf(0)).toBe(0);
        }
    });

    // @spec NC-ZOO-VIEW-030
    test("every future sharing the highest differing is best, in rank order", () => {
        const ranked = rankFutures([result(0, 0), result(1, 40), result(2, 90), result(3, 90), result(4, 12), result(5, 90)]);
        expect([...ranked.best]).toEqual([2, 3, 5]);
        expect(ranked.best.size).toBe(3);
        expect([...ranked.best]).toEqual(ranked.order.slice(0, ranked.best.size));
        expect(rankFutures([result(0, 0), result(1, 5), result(2, 4)]).best).toEqual(new Set([1]));
    });

    // @spec NC-ZOO-VIEW-030
    test("when no lever changed anything every future is best, the baseline first", () => {
        const ranked = rankFutures([result(2, 0), result(0, 0), result(1, 0)]);
        expect(ranked.order).toEqual([0, 1, 2]);
        expect([...ranked.best]).toEqual([0, 1, 2]);
        expect(ranked.entryOf(ranked.order[0]!)).toBeUndefined(); // the first of the best is the baseline: no incumbent for the next refresh
    });

    // @spec NC-ZOO-VIEW-030, NC-ZOO-VIEW-028
    test("a future with rejected != 0 is out of the ranking, the best and the counts", () => {
        const input = [result(0, 0), result(1, 40), result(2, 999, { rejected: 2 }), result(3, 90), result(4, 90, { rejected: 5 }), result(5, 12)];
        const ranked = rankFutures(input);
        expect(ranked.order).toEqual([3, 1, 5, 0]);
        expect([...ranked.best]).toEqual([3]);
        for (const id of [2, 4]) {
            expect(ranked.scoreOf(id)).toBeUndefined();
            expect(ranked.fateOf(id)).toBeUndefined();
            expect(ranked.pathLength(id)).toBeUndefined();
            expect(ranked.aliveOf(id)).toBeUndefined();
            expect(ranked.entryOf(id)).toBeUndefined();
        }
        // when the highest scorer is the rejected one, the best is the highest of the rest
        expect([...rankFutures([result(0, 0), result(1, 70, { rejected: 1 }), result(2, 30), result(3, 30)]).best]).toEqual([2, 3]);
    });

    // @spec NC-ZOO-VIEW-030
    test("the fate is the hero's alive flag at the horizon, the last flag", () => {
        const ranked = rankFutures([
            result(1, 10, { heroFlags: flags(7) }), // alive throughout
            result(2, 10, { heroFlags: flags(3) }), // dead from the third tick
            result(3, 10, { heroFlags: flags(6) }), // dead only at the horizon itself
            result(4, 10, { heroFlags: flags(1) }), // dead after the fork tick
            result(5, 10, { heroFlags: [1, 1, 1, 1, 1, 0, 1] }), // the horizon's flag decides, whatever came before it
        ]);
        expect([1, 2, 3, 4, 5].map((id) => ranked.fateOf(id))).toEqual([true, false, false, false, true]);
        // the number of ranked futures whose fate is alive
        expect(ranked.order.filter((id) => ranked.fateOf(id)).length).toBe(2);
    });

    // @spec NC-ZOO-VIEW-030
    test("the hero path is the entries up to the first flag 0, inclusive: its length is that entry's position + 1", () => {
        const ranked = rankFutures([
            result(1, 10, { heroFlags: flags(7) }), // all 7 entries alive: the whole path
            result(2, 10, { heroFlags: flags(3) }), // [1, 1, 1, 0, 0, 0, 0]: entries 0..3
            result(3, 10, { heroFlags: flags(1) }), // [1, 0, ...]: entries 0..1
            result(4, 10, { heroFlags: flags(6) }), // dies at the horizon: all 7
            result(5, 10, { heroFlags: flags(0) }), // dead at the fork tick: the first entry alone
            result(6, 10, { heroFlags: new Int32Array([1, 1, 0, 1, 0, 0, 0]) }), // typed arrays are flags too
        ]);
        expect([1, 2, 3, 4, 5, 6].map((id) => ranked.pathLength(id))).toEqual([7, 4, 2, 7, 1, 3]);
    });

    // @spec NC-ZOO-VIEW-030
    test("the score is differing; alive, the entry and the flags of a future are carried for the HUD and the next refresh", () => {
        const ranked = rankFutures([result(0, 0, { alive: 4000 }), result(7, 61, { alive: 3977, entry: 42 })]);
        expect(ranked.scoreOf(7)).toBe(61);
        expect(ranked.aliveOf(7)).toBe(3977);
        expect(ranked.aliveOf(0)).toBe(4000);
        expect(ranked.entryOf(7)).toBe(42);
        expect(ranked.entryOf(0)).toBeUndefined();
    });

    // @spec NC-ZOO-VIEW-030
    test("no futures give an empty ranking; the input is not reordered", () => {
        const none = rankFutures([]);
        expect(none.order).toEqual([]);
        expect(none.best.size).toBe(0);
        expect(rankFutures([result(0, 0, { rejected: 3 })]).order).toEqual([]);
        const input = [result(2, 5), result(0, 0), result(1, 9)];
        rankFutures(input);
        expect(input.map((r) => r.id)).toEqual([2, 0, 1]);
    });
});

// ---------------------------------------------------------------------------------------------------------------------
// NC-ZOO-VIEW-032: the choice rule of a press
// ---------------------------------------------------------------------------------------------------------------------

describe("pickFuture (NC-ZOO-VIEW-032)", () => {
    const ends = [
        { id: 0, x: 100, y: 100 }, // the baseline's end
        { id: 3, x: 300, y: 200 },
        { id: 7, x: 310, y: 205 },
        { id: 9, x: 600, y: 400 },
    ];
    const best = [7, 3]; // in rank order

    // @spec NC-ZOO-VIEW-032
    test("the future whose ribbon end is nearest to the pointer, within 40 CSS pixels, is chosen", () => {
        expect(pickFuture({ x: 305, y: 203 }, ends, best)).toBe(7); // 5.4 px from 7's end, 5.8 from 3's
        expect(pickFuture({ x: 290, y: 200 }, ends, best)).toBe(3); // 10 px from 3's, 20.6 from 7's
        expect(pickFuture({ x: 610, y: 410 }, ends, best)).toBe(9); // not among the best: a nearer end wins over the best
        expect(pickFuture({ x: 95, y: 90 }, ends, best)).toBe(0); // the baseline can be chosen
    });

    // @spec NC-ZOO-VIEW-032
    test("with no end within 40 CSS pixels the first of the best is chosen", () => {
        expect(pickFuture({ x: 500, y: 500 }, ends, best)).toBe(7);
        expect(pickFuture({ x: 500, y: 500 }, ends, [3, 7])).toBe(3);
        expect(pickFuture({ x: 0, y: 0 }, [], best)).toBe(7);
        expect(pickFuture({ x: 500, y: 500 }, ends, new Set([9, 0]))).toBe(9); // the best as the ranking's set, in its order
    });

    // @spec NC-ZOO-VIEW-032
    test("the radius is 40 CSS pixels, inclusive", () => {
        expect(PICK_RADIUS_PX).toBe(40);
        const three = [ends[1]!]; // the end of future 3 alone, at (300, 200)
        expect(pickFuture({ x: 340, y: 200 }, three, [7])).toBe(3); // exactly 40 px from 3's end
        expect(pickFuture({ x: 324, y: 232 }, three, [7])).toBe(3); // 24 right and 32 down: a 3-4-5 triangle, 40 px exactly
        expect(pickFuture({ x: 340.5, y: 200 }, three, [7])).toBe(7); // 40.5 px: outside, the first of the best
        expect(pickFuture({ x: 339.5, y: 200 }, three, [7])).toBe(3); // 39.5 px: inside
    });

    // @spec NC-ZOO-VIEW-032
    test("two ends at the same distance go to the earlier job", () => {
        const twins = [{ id: 5, x: 120, y: 100 }, { id: 2, x: 80, y: 100 }];
        expect(pickFuture({ x: 100, y: 100 }, twins, [5])).toBe(2);
        expect(pickFuture({ x: 100, y: 100 }, [...twins].reverse(), [5])).toBe(2);
    });

    // @spec NC-ZOO-VIEW-032
    test("with nothing near and nothing best there is no choice", () => {
        expect(pickFuture({ x: 500, y: 500 }, ends, [])).toBeUndefined();
        expect(pickFuture({ x: 500, y: 500 }, [], new Set())).toBeUndefined();
    });

    // @spec NC-ZOO-VIEW-032
    test("a pointer that is not a position chooses the first of the best", () => {
        expect(pickFuture({ x: Number.NaN, y: 0 }, ends, best)).toBe(7);
    });
});

// ---------------------------------------------------------------------------------------------------------------------
// NC-ZOO-VIEW-035: the tuner
// ---------------------------------------------------------------------------------------------------------------------

describe("withinBand: are the frame statistics within the band (NC-ZOO-VIEW-035)", () => {
    // 1000 / p99 >= 0.9 x min(band, 1000 / median), with p99 and median the frame times of the last 120 frames, in milliseconds

    // @spec NC-ZOO-VIEW-035
    test("a vsync 60 Hz display holds the 60 band: 1000 / 16.9 = 59.2 >= 0.9 x min(60, 60.0) = 54", () => {
        expect(withinBand(16.9, 16.67, 60)).toBe(true);
        expect(withinBand(16.67, 16.67, 60)).toBe(true);
    });

    // @spec NC-ZOO-VIEW-035
    test("the band is capped by the display's own rate, so the 144 band is held on a 60 Hz display that runs at 60", () => {
        expect(withinBand(16.9, 16.67, 144)).toBe(true); // min(144, 1000 / 16.67 = 59.99) = 59.99
        expect(withinBand(25, 16.67, 144)).toBe(false);
    });

    // @spec NC-ZOO-VIEW-035
    test("a 99th-percentile frame of 25 ms (40 fps) on that display is out of the 60 band", () => {
        expect(withinBand(25, 16.67, 60)).toBe(false); // 40 < 54
        expect(withinBand(25, 16.67, 20)).toBe(true); // 40 >= 0.9 x min(20, 60) = 18
    });

    // @spec NC-ZOO-VIEW-035
    test("a 144 Hz display holds the 144 band at 138.9 fps and falls out of it at 100", () => {
        expect(withinBand(7.2, 6.94, 144)).toBe(true); // 138.9 >= 0.9 x min(144, 144.09) = 129.6
        expect(withinBand(10, 6.94, 144)).toBe(false); // 100 < 129.6
        expect(withinBand(10, 6.94, 60)).toBe(true); // 100 >= 0.9 x 60
    });

    // @spec NC-ZOO-VIEW-035
    test("the tolerance is 0.9 of the band: 18.5 ms passes on a 60 Hz display at band 60, 18.6 ms does not", () => {
        expect(withinBand(18.5, 16.6667, 60)).toBe(true); // 54.05 >= 53.9999
        expect(withinBand(18.6, 16.6667, 60)).toBe(false); // 53.76 < 53.9999
    });

    // @spec NC-ZOO-VIEW-035
    test("a slow display is judged against its own rate or the band, whichever is lower", () => {
        expect(withinBand(45, 40, 60)).toBe(false); // 22.2 fps < 0.9 x min(60, 25) = 22.5
        expect(withinBand(42, 40, 60)).toBe(true); // 23.8 >= 22.5
        expect(withinBand(45, 40, 20)).toBe(true); // 22.2 >= 0.9 x min(20, 25) = 18
    });

    // @spec NC-ZOO-VIEW-035
    test("a window with no frame is within the band", () => {
        // FrameStats reports a median and a 99th percentile of 0 for an empty window
        expect(withinBand(0, 0, 60)).toBe(true);
        expect(withinBand(0, 0, 144)).toBe(true);
        expect(withinBand(Number.NaN, Number.NaN, 20)).toBe(true);
        const empty = new FrameStats().snapshot();
        expect(withinBand(empty.p99Ms, empty.medianMs, 60)).toBe(true);
    });

    // @spec NC-ZOO-VIEW-035, NC-ZOO-VIEW-010
    test("fed by the HUD's frame statistics: one slow frame in 120 does not leave the band, two do", () => {
        const stats = new FrameStats();
        for (let i = 0; i < 119; i++) stats.frame(1 / 60, 0, 0);
        stats.frame(0.1, 0, 0); // one 100 ms frame: the 99th percentile (nearest rank 119 of 120) is still a 16.7 ms frame
        let s = stats.snapshot();
        expect(withinBand(s.p99Ms, s.medianMs, 60)).toBe(true);
        stats.frame(0.1, 0, 0);
        s = stats.snapshot();
        expect(s.p99Ms).toBeCloseTo(100, 6);
        expect(withinBand(s.p99Ms, s.medianMs, 60)).toBe(false);
    });
});

describe("tuneN: the next N after a refresh of the fan (NC-ZOO-VIEW-035)", () => {
    // @spec NC-ZOO-VIEW-035
    test("N grows to ceil(1.25 N) when the refresh took at most 400 ms and the statistics are within the band", () => {
        expect([2, 3, 4, 8, 10, 13, 17, 22, 28, 35, 44].map((n) => tuneN(n, 100, true, 49))).toEqual([3, 4, 5, 10, 13, 17, 22, 28, 35, 44, 49]);
        expect(tuneN(8, 0, true, 49)).toBe(10);
    });

    // @spec NC-ZOO-VIEW-035
    test("from the start N it climbs to N_max and stays there", () => {
        expect(N_START).toBe(8);
        let n = N_START;
        const path = [n];
        for (let step = 0; step < 12; step++) path.push((n = tuneN(n, 120, true, 49)));
        expect(path.slice(0, 10)).toEqual([8, 10, 13, 17, 22, 28, 35, 44, 49, 49]);
        expect(path.at(-1)).toBe(49);
    });

    // @spec NC-ZOO-VIEW-035
    test("growth stops at N_max", () => {
        expect(tuneN(8, 100, true, 9)).toBe(9);
        expect(tuneN(9, 100, true, 9)).toBe(9);
        expect(tuneN(48, 100, true, 49)).toBe(49);
        expect(tuneN(2, 100, true, 2)).toBe(2);
    });

    // @spec NC-ZOO-VIEW-035
    test("N shrinks to floor(0.9 N), not below 2, when the refresh was slow", () => {
        expect([49, 40, 30, 20, 10, 8, 7, 3, 2].map((n) => tuneN(n, 500, true, 49))).toEqual([44, 36, 27, 18, 9, 7, 6, 2, 2]);
    });

    // @spec NC-ZOO-VIEW-035
    test("N shrinks when the statistics are out of the band, however fast the refresh", () => {
        expect(tuneN(20, 10, false, 49)).toBe(18);
        expect(tuneN(2, 10, false, 49)).toBe(2);
    });

    // @spec NC-ZOO-VIEW-035
    test("both conditions are needed to grow, and the refresh budget of 400 ms is inclusive", () => {
        expect(tuneN(20, 400, true, 49)).toBe(25); // at the budget: grow
        expect(tuneN(20, 400.001, true, 49)).toBe(18); // just over it: shrink
        expect(tuneN(20, 400, false, 49)).toBe(18);
        expect(tuneN(20, 900, false, 49)).toBe(18);
        expect(tuneN(20, Number.NaN, true, 49)).toBe(18); // no usable refresh time is no evidence of speed
    });

    // @spec NC-ZOO-VIEW-035
    test("for every N in 2..N_max the next N is within 2..N_max", () => {
        for (const nMax of [2, 3, 8, 16, 48, 49]) {
            for (let n = 2; n <= nMax; n++) {
                for (const [ms, within] of [[100, true], [500, true], [100, false], [500, false]] as const) {
                    const next = tuneN(n, ms, within, nMax);
                    expect(next, `n ${n} nMax ${nMax} ${ms} ${within}`).toBeGreaterThanOrEqual(2);
                    expect(next, `n ${n} nMax ${nMax} ${ms} ${within}`).toBeLessThanOrEqual(nMax);
                    if (ms === 100 && within) expect(next).toBeGreaterThanOrEqual(n);
                    else expect(next).toBeLessThanOrEqual(n);
                }
            }
        }
    });

    // @spec NC-ZOO-VIEW-035
    test("the shrink step stays within N_max too, the pool having shrunk below N: N <- min(N_max, max(2, floor(0.9 N)))", () => {
        expect(tuneN(49, 500, true, 30)).toBe(30); // a slow refresh: floor(0.9 x 49) = 44 would exceed the pool
        expect(tuneN(49, 100, false, 30)).toBe(30); // statistics out of the band
        expect(tuneN(49, 900, false, 30)).toBe(30); // both
        expect(tuneN(49, 500, true, 5)).toBe(5);
        expect(tuneN(49, 500, true, 44)).toBe(44); // exactly at the pool
        expect(tuneN(30, 500, true, 40)).toBe(27); // inside the pool the step is the plain 0.9
        expect(tuneN(40, 100, true, 30)).toBe(30); // growth is held to the pool as well
    });

    // @spec NC-ZOO-VIEW-035
    test("for any N up to 49 and any pool of 2..49, even a pool smaller than N, the next N is within 2..N_max, and a shrink is never above N", () => {
        for (let nMax = 2; nMax <= 49; nMax++) {
            for (let n = 2; n <= 49; n++) {
                for (const [ms, within] of [[100, true], [500, true], [100, false], [500, false]] as const) {
                    const next = tuneN(n, ms, within, nMax);
                    const label = `n ${n} nMax ${nMax} ${ms} ${within}`;
                    expect(next, label).toBeGreaterThanOrEqual(2);
                    expect(next, label).toBeLessThanOrEqual(nMax);
                    if (!(ms === 100 && within)) expect(next, label).toBeLessThanOrEqual(n);
                }
            }
        }
    });
});
