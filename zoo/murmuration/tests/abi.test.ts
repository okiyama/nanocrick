import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { ZOO_EXPORT_NAMES, ZooModule, type ZooExports } from "../src/sim/module";
import { bytesAt, exportsOf, need3D, needFlockStats, readConsts, STATUS, TICK_NS, withHandle } from "./helpers";

/** `withHandle` on a module that has the three-dimensional ABI; fails with a clear message when it does not. */
async function withHandle3D<T>(slotCount: number, fn: Parameters<typeof withHandle<T>>[1]): Promise<T> {
    await need3D();
    return withHandle(slotCount, fn);
}

/** `withHandle` on a module that also exports `nz_flock_stats`. */
async function withHandleStats<T>(slotCount: number, fn: Parameters<typeof withHandle<T>>[1]): Promise<T> {
    await needFlockStats();
    return withHandle(slotCount, fn);
}

/** Parameter counts stated by the zoo-design.md §10 table (handle included). */
const ARITY: Record<string, number> = {
    nz_create: 1,
    nz_destroy: 1,
    nz_record_ptr: 1,
    nz_encode_command: 15,
    nz_encode_control: 4,
    nz_encode_poison: 1,
    nz_ingest: 1,
    nz_table_ptr: 1,
    nz_table_len: 1,
    nz_ring_slot: 2,
    nz_current_tick: 1,
    nz_epoch: 1,
    nz_window_low: 1,
    nz_alive: 2,
    nz_lowest_dead_slot: 2,
    nz_entity_near: 4,
    nz_slots_of_type: 4,
    nz_dlq_count: 1,
    nz_last_dlq_reason: 1,
    nz_dlq_copy: 3,
    nz_dlq_digest: 2,
    nz_state_root: 2,
    nz_image_len: 1,
    nz_image_ptr: 1,
    nz_restore: 3,
    nz_audio_drain: 3,
    nz_audio_dropped: 1,
    nz_gen: 9,
    nz_layout_json: 2,
    nz_consts_json: 2,
    nz_ground_z: 2,
    nz_flock_stats: 3,
    nz_alloc: 1,
    nz_free: 2,
};

/** Integer square root of a non-negative `bigint` (floor). */
function isqrt(v: bigint): bigint {
    if (v < 2n) return v;
    let x = v;
    let y = (x + 1n) / 2n;
    while (y < x) {
        x = y;
        y = (x + v / x) / 2n;
    }
    return x;
}

describe("wasm ABI exports", () => {
    // @spec NC-ZOO-ABI-001
    test("every export of the design table exists with the stated arity, and memory is exported", async () => {
        const ex = (await exportsOf()) as unknown as Record<string, unknown>;
        for (const name of ZOO_EXPORT_NAMES) expect(ex[name], name).toBeDefined();
        expect(ex.memory).toBeInstanceOf(WebAssembly.Memory);
        for (const [name, arity] of Object.entries(ARITY)) {
            expect(typeof ex[name], name).toBe("function");
            expect((ex[name] as Function).length, `${name} arity`).toBe(arity);
        }
    });

    // @spec NC-ZOO-ABI-001
    test("u64 values cross as BigInt", async () => {
        await withHandle(256, (ex, h) => {
            expect(typeof ex.nz_current_tick(h)).toBe("bigint");
            expect(typeof ex.nz_epoch(h)).toBe("bigint");
            expect(typeof ex.nz_window_low(h)).toBe("bigint");
            expect(typeof ex.nz_dlq_count(h)).toBe("bigint");
            expect(typeof ex.nz_audio_dropped(h)).toBe("bigint");
        });
    });
});

describe("typed wrapper", () => {
    // @spec NC-ZOO-ABI-001, NC-ZOO-ABI-005
    test("flockStats(species) calls nz_flock_stats(h, species, out) and returns {n, cx, cy, cz, r} from the five i32s it wrote, n also being the return value", () => {
        const memory = new WebAssembly.Memory({ initial: 1 });
        let next = 64;
        let seen: { h: number; out: number } | undefined;
        const fake = {
            memory,
            nz_alloc: (len: number) => {
                const at = next;
                next += (len + 7) & ~7;
                return at;
            },
            nz_free: () => {},
            nz_flock_stats: (h: number, species: number, out: number) => {
                expect(species).toBe(4);
                seen = { h, out };
                new Int32Array(memory.buffer, out, 5).set([12, -1_500_000, 2_000_000, 9_000_000, 3_250_000]);
                return 12;
            },
        } as unknown as ZooExports;
        const m = new ZooModule(fake, 7, 256);
        expect(m.flockStats()).toEqual({ n: 12, cx: -1_500_000, cy: 2_000_000, cz: 9_000_000, r: 3_250_000 });
        expect(seen!.h).toBe(7);
        expect(seen!.out).toBeGreaterThan(0);
    });

    // @spec NC-ZOO-ABI-001
    test("the export list of the wrapper names nz_flock_stats", () => {
        expect(ZOO_EXPORT_NAMES).toContain("nz_flock_stats" as never);
    });
});

describe("nz_create / memory", () => {
    // @spec NC-ZOO-ABI-002
    test("slot_count outside 1..=65536 returns 0; a valid count returns a non-zero handle", async () => {
        const ex = await exportsOf();
        expect(ex.nz_create(0)).toBe(0);
        expect(ex.nz_create(65537)).toBe(0);
        const h = ex.nz_create(256);
        expect(h).not.toBe(0);
        ex.nz_destroy(h);
    });

    // @spec NC-ZOO-ABI-002
    test("after nz_create, no call other than nz_alloc grows the module's memory", async () => {
        await withHandle(256, (ex, h) => {
            const out = ex.nz_alloc(32 * 1024);
            const baseline = ex.memory.buffer.byteLength;
            for (let t = 0n; t < 100n; t++) {
                ex.nz_encode_control(h, STATUS.TICK, t, t * TICK_NS);
                expect(ex.nz_ingest(h)).toBe(3);
            }
            ex.nz_encode_poison(h);
            ex.nz_ingest(h);
            ex.nz_state_root(h, out);
            ex.nz_dlq_copy(h, out, 16);
            ex.nz_dlq_digest(h, out);
            ex.nz_audio_drain(h, out, 16);
            ex.nz_encode_control(h, STATUS.CHECKPOINT, 1n, 100n * TICK_NS);
            expect(ex.nz_ingest(h)).toBe(4);
            expect(ex.nz_image_len(h)).toBeGreaterThan(0);
            expect(ex.memory.buffer.byteLength).toBe(baseline);
        });
    });
});

describe("nz_ingest return codes", () => {
    // @spec NC-ZOO-ABI-003
    test("TICK at tick 0 returns 3 and advances the clock", async () => {
        await withHandle(256, (ex, h) => {
            ex.nz_encode_control(h, STATUS.TICK, 0n, 0n);
            expect(ex.nz_ingest(h)).toBe(3);
            expect(ex.nz_current_tick(h)).toBe(1n);
        });
    });

    // @spec NC-ZOO-ABI-003
    test("a poison record returns 2 and counts in the DLQ with reason 1", async () => {
        await withHandle(256, (ex, h) => {
            ex.nz_encode_poison(h);
            expect(ex.nz_ingest(h)).toBe(2);
            expect(ex.nz_dlq_count(h)).toBe(1n);
            expect(ex.nz_last_dlq_reason(h)).toBe(1); // 1 POISON_MARKED (zoo-design.md §8.3)
        });
    });

    // @spec NC-ZOO-ABI-003
    test("a CHECKPOINT at the current tick returns 4", async () => {
        await withHandle(256, (ex, h) => {
            ex.nz_encode_control(h, STATUS.CHECKPOINT, 1n, 0n);
            expect(ex.nz_ingest(h)).toBe(4);
            expect(ex.nz_epoch(h)).toBe(1n);
        });
    });

    // @spec NC-ZOO-ABI-003
    test("END_OF_STREAM returns 5 and every later record returns 6", async () => {
        await withHandle(256, (ex, h) => {
            ex.nz_encode_control(h, STATUS.EOS, 0n, 0n);
            expect(ex.nz_ingest(h)).toBe(5);
            ex.nz_encode_control(h, STATUS.TICK, 0n, 0n);
            expect(ex.nz_ingest(h)).toBe(6);
            ex.nz_encode_poison(h);
            expect(ex.nz_ingest(h)).toBe(6);
            expect(ex.nz_current_tick(h)).toBe(0n);
        });
    });

    // @spec NC-ZOO-ABI-003
    test("a SPAWN at the current tick returns 0 and a late command returns 1", async () => {
        await withHandle3D(256, (ex, h) => {
            const spawn = (slot: number, tick: bigint) =>
                ex.nz_encode_command(h, 1, slot, slot, 1, tick, 1000, 2000, 2_000_000, 1500, 0, 0, 3, 0, 0);
            spawn(64, 0n); // boids live at slots >= 64 (NC-ZOO-IN-006)
            expect(ex.nz_ingest(h)).toBe(0);
            for (let t = 0n; t < 3n; t++) {
                ex.nz_encode_control(h, STATUS.TICK, t, t * TICK_NS);
                ex.nz_ingest(h);
            }
            spawn(65, 1n); // target_tick 1 < current_tick 3, inside the window
            expect(ex.nz_ingest(h)).toBe(1);
        });
    });
});

describe("nz_restore", () => {
    // @spec NC-ZOO-ABI-004
    test("garbage returns 1 and leaves the simulation unchanged", async () => {
        await withHandle(256, (ex, h) => {
            const before = new Uint8Array(bytesAt(ex, ex.nz_table_ptr(h), ex.nz_table_len(h)));
            const len = 8192;
            const ptr = ex.nz_alloc(len);
            bytesAt(ex, ptr, len).fill(0xab);
            expect(ex.nz_restore(h, ptr, len)).toBe(1);
            expect(ex.nz_restore(h, ptr, 0)).toBe(1);
            expect(ex.nz_current_tick(h)).toBe(0n);
            expect(bytesAt(ex, ex.nz_table_ptr(h), ex.nz_table_len(h))).toEqual(before);
        });
    });
});

describe("queries and buffer conventions", () => {
    // @spec NC-ZOO-ABI-005
    test("nz_ring_slot is 0 outside the window and non-zero at tick 0 on a fresh instance", async () => {
        await withHandle(256, (ex, h) => {
            expect(ex.nz_ring_slot(h, 1n)).toBe(0);
            expect(ex.nz_ring_slot(h, 1000n)).toBe(0);
            expect(ex.nz_ring_slot(h, 0n)).not.toBe(0);
        });
    });

    // @spec NC-ZOO-ABI-005
    test("nz_entity_near is -1 with no boid alive", async () => {
        await withHandle3D(256, (ex, h) => {
            expect(ex.nz_entity_near(h, 0, 0, 0)).toBe(-1);
        });
    });

    // @spec NC-ZOO-ABI-005
    test("nz_entity_near returns the nearest alive boid, the lowest slot on a tie, and ignores predators", async () => {
        await withHandle3D(256, (ex, h) => {
            const spawn = (slot: number, type: number, x: number, z = 1_000_000) => {
                ex.nz_encode_command(h, 1, slot, slot, 1, 0n, x, 0, z, 1500, 0, 0, 3, type, 0);
                expect(ex.nz_ingest(h)).toBe(0);
            };
            // boids and predators live at slots >= 64 (NC-ZOO-IN-006)
            spawn(69, 0, 1_000_000);
            spawn(67, 0, -1_000_000); // equidistant from (0, 0, 1 m) with slot 69
            spawn(65, 1, 10); // a predator at the origin is not a boid
            expect(ex.nz_entity_near(h, 0, 0, 1_000_000)).toBe(67);
            expect(ex.nz_entity_near(h, 900_000, 0, 1_000_000)).toBe(69);
        });
    });

    // @spec NC-ZOO-ABI-005
    test("nz_entity_near measures the three-dimensional squared distance: altitude counts, and a three-dimensional tie goes to the lowest slot", async () => {
        await withHandle3D(256, (ex, h) => {
            const spawn = (slot: number, x: number, y: number, z: number) => {
                ex.nz_encode_command(h, 1, slot, slot, 1, 0n, x, y, z, 1500, 0, 0, 3, 0, 0);
                expect(ex.nz_ingest(h)).toBe(0);
            };
            // boids live at slots >= 64 (NC-ZOO-IN-006)
            spawn(73, 500_000, 0, 12_000_000); // horizontally nearest to the origin, far above it
            spawn(68, 1_000_000, 0, 2_000_000); // nearest in three dimensions
            expect(ex.nz_entity_near(h, 0, 0, 0)).toBe(68);
            expect(ex.nz_entity_near(h, 0, 0, 12_000_000)).toBe(73);
            // equidistant in three dimensions: (1 m, 0, 7 m) and (-1 m, 0, 7 m) from (0, 0, 7 m) with slots 75 and 70
            spawn(75, 1_000_000, 0, 7_000_000);
            spawn(70, -1_000_000, 0, 7_000_000);
            expect(ex.nz_entity_near(h, 0, 0, 7_000_000)).toBe(70);
            // the same horizontal offset at a different altitude breaks the tie: (0, 0, 7 m) vs (1 m, 0, 7 m) and a boid at (0, 0, 9 m)
            spawn(66, 0, 0, 9_000_000);
            expect(ex.nz_entity_near(h, 0, 0, 8_600_000)).toBe(66);
        });
    });

    // @spec NC-ZOO-ABI-005
    test("nz_slots_of_type lists the alive slots of a type in ascending order and returns the full count", async () => {
        await withHandle3D(256, (ex, h) => {
            const spawn = (slot: number, type: number) => {
                ex.nz_encode_command(h, 1, slot, slot, 1, 0n, 1000 * slot, 0, 1_000_000, 0, 0, 0, 1, type, 0);
                expect(ex.nz_ingest(h)).toBe(0);
            };
            // predators and boids live at slots >= 64, trees below (NC-ZOO-IN-006)
            spawn(73, 1);
            spawn(66, 1);
            spawn(5, 3);
            spawn(71, 0);
            const ptr = ex.nz_alloc(16 * 4);
            expect(ex.nz_slots_of_type(h, 1, ptr, 16)).toBe(2);
            expect(Array.from(new Uint32Array(ex.memory.buffer, ptr, 2))).toEqual([66, 73]);
            expect(ex.nz_slots_of_type(h, 3, ptr, 16)).toBe(1);
            expect(ex.nz_slots_of_type(h, 1, ptr, 1)).toBe(2); // full count even when the buffer is short
        });
    });

    // @spec NC-ZOO-ABI-005
    test("nz_flock_stats writes n and the centroid (truncating division) and the rms radius of the alive boids only, returns n, and writes five i32s", async () => {
        await withHandleStats(256, (ex, h) => {
            const out = ex.nz_alloc(32);
            const view = () => new Int32Array(ex.memory.buffer, out, 8);
            const sentinel = () => view().fill(0x5a5a5a5a);
            const stats = () => {
                sentinel();
                const n = ex.nz_flock_stats(h, 4, out);
                return { n, words: Array.from(view().subarray(0, 5)), tail: Array.from(view().subarray(5, 8)) };
            };

            // no boid alive: all five zero, returns 0
            expect(stats()).toMatchObject({ n: 0, words: [0, 0, 0, 0, 0] });

            const spawn = (slot: number, type: number, x: number, y: number, z: number) => {
                ex.nz_encode_command(h, 1, slot, slot, 1, 0n, x, y, z, 0, 0, 0, 1, type, 0);
                expect(ex.nz_ingest(h)).toBe(0);
            };
            // one boid: its own position, radius 0
            spawn(64, 0, -7_000_000, 3_000_000, 9_000_000);
            expect(stats()).toMatchObject({ n: 1, words: [1, -7_000_000, 3_000_000, 9_000_000, 0] });

            // x sums to -4 over three boids: the centroid truncates toward zero (-1, not -2); a predator and a tree are not counted
            spawn(65, 0, -1, 0, 8_000_000);
            spawn(66, 0, -2, 4_000_000, 10_000_000);
            spawn(67, 1, 15_000_000, 15_000_000, 16_000_000); // a predator
            spawn(5, 3, 14_000_000, -14_000_000, 3_000_000); // a tree
            // reset the first boid to x = -1 by despawning it and spawning another in its slot
            ex.nz_encode_command(h, 4, 64, 64, 1, 0n, 0, 0, 0, 0, 0, 0, 0, 0, 0);
            expect(ex.nz_ingest(h)).toBe(0);
            spawn(64, 0, -1, 4_000_000, 9_000_000);
            const points = [
                [-1, 4_000_000, 9_000_000],
                [-1, 0, 8_000_000],
                [-2, 4_000_000, 10_000_000],
            ];
            const sum = [0, 1, 2].map((a) => points.reduce((acc, p) => acc + p[a]!, 0));
            const centroid = sum.map((v) => Math.trunc(v / 3));
            expect(centroid[0]).toBe(-1);
            const squares = points.reduce((acc, p) => acc + p.reduce((q, v, a) => q + BigInt(v - centroid[a]!) ** 2n, 0n), 0n);
            const want = [3, ...centroid, Number(isqrt(squares / 3n))];
            const got = stats();
            expect(got.n).toBe(3);
            expect(got.words).toEqual(want);
            expect(got.tail).toEqual([0x5a5a5a5a, 0x5a5a5a5a, 0x5a5a5a5a]); // exactly five i32s are written

            // a despawned boid leaves the flock
            ex.nz_encode_command(h, 4, 66, 66, 1, 0n, 0, 0, 0, 0, 0, 0, 0, 0, 0);
            expect(ex.nz_ingest(h)).toBe(0);
            expect(stats().n).toBe(2);
        });
    });

    // @spec NC-ZOO-ABI-005
    test("nz_flock_stats on the genesis flock equals the centroid and the rms radius computed from the table bytes in 128-bit-safe arithmetic", async () => {
        await withHandleStats(8192, (ex, h) => {
            const genesis = new Uint8Array(readFileSync(`${import.meta.dir}/../public/genesis.bin`));
            const record = ex.nz_record_ptr(h);
            for (let at = 0; at < genesis.length; at += 128) {
                bytesAt(ex, record, 128).set(genesis.subarray(at, at + 128));
                ex.nz_ingest(h);
            }
            const table = bytesAt(ex, ex.nz_table_ptr(h), ex.nz_table_len(h));
            const words = new Int32Array(table.slice().buffer);
            const boids: number[][] = [];
            for (let s = 0; s < 8192; s++) {
                const o = s * 16;
                if ((words[o + 7]! & 1) === 1 && (words[o + 6]! & 0xffff) === 0) boids.push([words[o]!, words[o + 1]!, words[o + 10]!]);
            }
            expect(boids.length).toBeGreaterThan(1000);
            const n = BigInt(boids.length);
            const centroid = [0, 1, 2].map((a) => boids.reduce((acc, p) => acc + BigInt(p[a]!), 0n) / n);
            const squares = boids.reduce((acc, p) => acc + p.reduce((q, v, a) => q + (BigInt(v) - centroid[a]!) ** 2n, 0n), 0n);
            const out = ex.nz_alloc(32);
            expect(ex.nz_flock_stats(h, 4, out)).toBe(boids.length);
            expect(Array.from(new Int32Array(ex.memory.buffer, out, 5))).toEqual([
                boids.length,
                ...centroid.map(Number),
                Number(isqrt(squares / n)),
            ]);
        });
    });

    // @spec NC-ZOO-ABI-005
    test("nz_lowest_dead_slot returns the lowest non-alive slot >= from, or -1", async () => {
        await withHandle3D(256, (ex, h) => {
            expect(ex.nz_lowest_dead_slot(h, 0)).toBe(0);
            ex.nz_encode_command(h, 1, 0, 0, 1, 0n, 0, 0, 0, 0, 0, 0, 1, 3, 0); // a tree in the static region (NC-ZOO-IN-006)
            expect(ex.nz_ingest(h)).toBe(0);
            ex.nz_encode_command(h, 1, 64, 64, 1, 0n, 0, 0, 1_000_000, 1500, 0, 0, 3, 0, 0); // a boid in the mobile region
            expect(ex.nz_ingest(h)).toBe(0);
            expect(ex.nz_lowest_dead_slot(h, 0)).toBe(1);
            expect(ex.nz_lowest_dead_slot(h, 64)).toBe(65);
            expect(ex.nz_lowest_dead_slot(h, 71)).toBe(71);
            expect(ex.nz_lowest_dead_slot(h, 256)).toBe(-1);
        });
    });

    // @spec NC-ZOO-ABI-005
    test("nz_gen and nz_layout_json write nothing and return the needed length when the buffer is too small", async () => {
        const ex = await exportsOf();
        const SENTINEL = 0xcd;
        const probe = (call: (ptr: number, cap: number) => number) => {
            const needed = call(0, 0);
            expect(needed).toBeGreaterThan(0);
            const ptr = ex.nz_alloc(needed);
            bytesAt(ex, ptr, needed).fill(SENTINEL);
            expect(call(ptr, 0)).toBe(needed);
            expect(call(ptr, needed - 1)).toBe(needed);
            expect(bytesAt(ex, ptr, needed).every((b) => b === SENTINEL)).toBe(true);
            expect(call(ptr, needed)).toBe(needed);
            expect(bytesAt(ex, ptr, needed).every((b) => b === SENTINEL)).toBe(false);
            return { ptr, needed };
        };
        const gen = probe((ptr, cap) => ex.nz_gen(1n, 128, 8, 0, 4n, 2n, 0, ptr, cap));
        expect(gen.needed % 128).toBe(0);
        const layout = probe((ptr, cap) => ex.nz_layout_json(ptr, cap));
        const rows = JSON.parse(new TextDecoder().decode(bytesAt(ex, layout.ptr, layout.needed)));
        expect(Array.isArray(rows)).toBe(true);
    });

    // @spec NC-ZOO-ABI-005
    test("nz_consts_json writes nothing and returns the needed length when the buffer is too small, then a JSON object keyed by name", async () => {
        const ex = await need3D();
        const SENTINEL = 0xcd;
        const needed = ex.nz_consts_json(0, 0);
        expect(needed).toBeGreaterThan(0);
        const ptr = ex.nz_alloc(needed);
        bytesAt(ex, ptr, needed).fill(SENTINEL);
        expect(ex.nz_consts_json(ptr, 0)).toBe(needed);
        expect(ex.nz_consts_json(ptr, needed - 1)).toBe(needed);
        expect(bytesAt(ex, ptr, needed).every((b) => b === SENTINEL)).toBe(true);
        expect(ex.nz_consts_json(ptr, needed)).toBe(needed);
        const consts = JSON.parse(new TextDecoder().decode(bytesAt(ex, ptr, needed)));
        expect(Array.isArray(consts)).toBe(false);
        expect(typeof consts).toBe("object");
    });

    // @spec NC-ZOO-ABI-005
    test("nz_consts_json holds the constants of zoo-design.md §3.4 with their design values", async () => {
        const ex = await need3D();
        const c = readConsts(ex);
        expect(c).toMatchObject({
            W: 2 ** 24,
            Z_MAX: 2 ** 24,
            H_HILL: 2 ** 22,
            R_HILL: 2 ** 23,
            R_HOME: 2 ** 23,
            V_MAX: 3000,
            VP_MAX: 3600,
            Z_CRUISE: 11 * 2 ** 20,
            Z_AIR: 8 * 2 ** 20,
            STATIC_SLOTS: 64,
            N_TREES: 28,
            TICK_NS: 50_000_000,
        });
    });

    // @spec NC-ZOO-ABI-005
    test("nz_ground_z is the hill: 4,194,304 at the origin, 0 at and beyond R_HILL, the paraboloid of zoo-design.md §3.5 between", async () => {
        const ex = await need3D();
        expect(ex.nz_ground_z(0, 0)).toBe(4_194_304);
        expect(ex.nz_ground_z(2 ** 23, 0)).toBe(0);
        expect(ex.nz_ground_z(0, -(2 ** 23))).toBe(0);
        expect(ex.nz_ground_z(2 ** 24, 2 ** 24)).toBe(0);
        // ground(x, y): q = (x² + y²) >> 16; 0 if q >= 2^30 else H_HILL - (H_HILL * q) / 2^30 (truncating)
        const reference = (x: number, y: number) => {
            const q = (BigInt(x) * BigInt(x) + BigInt(y) * BigInt(y)) >> 16n;
            return q >= 2n ** 30n ? 0 : Number(4_194_304n - (4_194_304n * q) / 2n ** 30n);
        };
        let seed = 12345;
        const next = () => ((seed = (Math.imul(seed, 1103515245) + 12345) >>> 0) / 2 ** 32) * 2 ** 25 - 2 ** 24;
        for (let i = 0; i < 200; i++) {
            const [x, y] = [Math.trunc(next() / 2), Math.trunc(next() / 2)];
            expect(ex.nz_ground_z(x, y), `(${x}, ${y})`).toBe(reference(x, y));
        }
        let previous = Infinity; // monotone non-increasing along a radius
        for (let r = 0; r <= 2 ** 23; r += 2 ** 17) {
            const g = ex.nz_ground_z(r, 0);
            expect(g).toBeLessThanOrEqual(previous);
            previous = g;
        }
    });

    // @spec NC-ZOO-ABI-005
    test("nz_dlq_copy and nz_audio_drain return counts and copy oldest first", async () => {
        await withHandle(256, (ex, h) => {
            // three different malformed records -> three DLQ records, in ingress order
            const ptr = ex.nz_alloc(256 * 128);
            for (let i = 0; i < 3; i++) {
                ex.nz_encode_poison(h);
                bytesAt(ex, ex.nz_record_ptr(h), 128)[0] = i; // sequence_id low byte marks the order
                expect(ex.nz_ingest(h)).toBe(2);
            }
            expect(ex.nz_dlq_copy(h, ptr, 256)).toBe(3);
            const out = bytesAt(ex, ptr, 3 * 128);
            expect([out[0], out[128], out[256]]).toEqual([0, 1, 2]);
            expect(ex.nz_dlq_copy(h, ptr, 2)).toBe(2);
            expect(ex.nz_audio_drain(h, ptr, 16)).toBe(0);
        });
    });
});

describe("encoder (three-dimensional commands)", () => {
    // @spec NC-ZOO-ABI-009
    test("nz_encode_command puts z and vz in WRE-POS-Z-UM and WRE-VEL-Z-MM-S, layout_id 3, record_flags bit 0, timestamp_ns = target_tick * 50,000,000", async () => {
        await withHandle3D(256, (ex, h) => {
            ex.nz_encode_command(h, 1, 7, 7, 1, 5n, 111, -222, 3_333_333, 444, -555, -666, 3, 0, 0);
            const rec = bytesAt(ex, ex.nz_record_ptr(h), 128);
            const v = new DataView(rec.buffer, rec.byteOffset, 128);
            expect(v.getUint8(23)).toBe(3); // layout_id ECS_COMMAND
            expect(v.getBigUint64(8, true)).toBe(5n * TICK_NS);
            expect(v.getBigUint64(64, true)).toBe(5n); // WRE-TARGET-TICK
            expect(v.getInt32(24, true)).toBe(111);
            expect(v.getInt32(28, true)).toBe(-222);
            expect(v.getInt32(32, true)).toBe(444);
            expect(v.getInt32(36, true)).toBe(-555);
            expect(v.getInt32(88, true)).toBe(3_333_333); // WRE-POS-Z-UM at payload 24
            expect(v.getInt32(92, true)).toBe(-666); // WRE-VEL-Z-MM-S at payload 28
            expect(v.getUint8(44) & 1).toBe(1); // record_flags bit 0
        });
    });

    // @spec NC-ZOO-ABI-009
    test("the record CRC covers the z fields: a command is accepted as encoded and dead-lettered with CRC_MISMATCH after one z byte changes", async () => {
        await withHandle3D(256, (ex, h) => {
            ex.nz_encode_command(h, 1, 71, 71, 1, 0n, 111, 222, 3_333_333, 444, 555, 666, 3, 0, 0); // a boid: slots >= 64 (NC-ZOO-IN-006)
            expect(ex.nz_ingest(h)).toBe(0);
            ex.nz_encode_command(h, 1, 72, 72, 1, 0n, 111, 222, 3_333_333, 444, 555, 666, 3, 0, 0);
            bytesAt(ex, ex.nz_record_ptr(h), 128)[88]! ^= 0x01;
            expect(ex.nz_ingest(h)).toBe(2);
            expect(ex.nz_last_dlq_reason(h)).toBe(4); // 4 CRC_MISMATCH
        });
    });
});

describe("nz_restore refusals", () => {
    // @spec NC-ZOO-ABI-004
    test("a committed image with one flipped byte returns 1 (validate_bytes) and leaves the simulation unchanged", async () => {
        await withHandle(256, (ex, h) => {
            ex.nz_encode_control(h, STATUS.CHECKPOINT, 1n, 0n);
            expect(ex.nz_ingest(h)).toBe(4);
            const len = ex.nz_image_len(h);
            const image = bytesAt(ex, ex.nz_image_ptr(h), len).slice();
            const ptr = ex.nz_alloc(len);
            const rootOf = () => {
                const out = ex.nz_alloc(32);
                ex.nz_state_root(h, out);
                return bytesAt(ex, out, 32).slice();
            };
            const root = rootOf();
            for (const at of [0, 4000, len >> 1, len - 1]) {
                const bad = image.slice();
                bad[at]! ^= 0xff;
                bytesAt(ex, ptr, len).set(bad);
                expect(ex.nz_restore(h, ptr, len), `byte ${at}`).toBe(1);
            }
            expect(rootOf()).toEqual(root);
            bytesAt(ex, ptr, len).set(image);
            expect(ex.nz_restore(h, ptr, len)).toBe(0);
        });
    });

    // Code 4 (a slot violating the SIM-014 bounds, e.g. an altitude above Z_MAX) needs an image whose Merkle
    // trailer is valid over the offending slot, which only the Rust side can build (savepoint writer in
    // zoo/sim/tests): there it is exercised for NC-ZOO-ABI-004 / NC-ZOO-SP-004. Not testable from the bun tier.
});
