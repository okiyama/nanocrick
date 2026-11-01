import { describe, expect, test } from "bun:test";
import { ZOO_EXPORT_NAMES } from "../src/sim/module";
import { bytesAt, exportsOf, STATUS, TICK_NS, withHandle } from "./helpers";

/** Parameter counts stated by the zoo-design.md §10 table (handle included). */
const ARITY: Record<string, number> = {
    nz_create: 1,
    nz_destroy: 1,
    nz_record_ptr: 1,
    nz_encode_command: 13,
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
    nz_entity_near: 3,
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
    nz_gen: 8,
    nz_layout_json: 2,
    nz_alloc: 1,
    nz_free: 2,
};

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
        await withHandle(256, (ex, h) => {
            const spawn = (slot: number, tick: bigint) =>
                ex.nz_encode_command(h, 1, slot, slot, 1, tick, 1000, 2000, 1500, 0, 3, 0, 0);
            spawn(0, 0n);
            expect(ex.nz_ingest(h)).toBe(0);
            for (let t = 0n; t < 3n; t++) {
                ex.nz_encode_control(h, STATUS.TICK, t, t * TICK_NS);
                ex.nz_ingest(h);
            }
            spawn(1, 1n); // target_tick 1 < current_tick 3, inside the window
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
        await withHandle(256, (ex, h) => {
            expect(ex.nz_entity_near(h, 0, 0)).toBe(-1);
        });
    });

    // @spec NC-ZOO-ABI-005
    test("nz_entity_near returns the nearest alive boid, the lowest slot on a tie, and ignores predators", async () => {
        await withHandle(256, (ex, h) => {
            const spawn = (slot: number, type: number, x: number) => {
                ex.nz_encode_command(h, 1, slot, slot, 1, 0n, x, 0, 1500, 0, 3, type, 0);
                expect(ex.nz_ingest(h)).toBe(0);
            };
            spawn(5, 0, 1_000_000);
            spawn(3, 0, -1_000_000); // equidistant from the origin with slot 5
            spawn(1, 1, 10); // a predator at the origin is not a boid
            expect(ex.nz_entity_near(h, 0, 0)).toBe(3);
            expect(ex.nz_entity_near(h, 900_000, 0)).toBe(5);
        });
    });

    // @spec NC-ZOO-ABI-005
    test("nz_slots_of_type lists the alive slots of a type in ascending order and returns the full count", async () => {
        await withHandle(256, (ex, h) => {
            const spawn = (slot: number, type: number) => {
                ex.nz_encode_command(h, 1, slot, slot, 1, 0n, 1000 * slot, 0, 0, 0, 1, type, 0);
                expect(ex.nz_ingest(h)).toBe(0);
            };
            spawn(9, 1);
            spawn(2, 1);
            spawn(5, 2);
            spawn(7, 0);
            const ptr = ex.nz_alloc(16 * 4);
            expect(ex.nz_slots_of_type(h, 1, ptr, 16)).toBe(2);
            expect(Array.from(new Uint32Array(ex.memory.buffer, ptr, 2))).toEqual([2, 9]);
            expect(ex.nz_slots_of_type(h, 2, ptr, 16)).toBe(1);
            expect(ex.nz_slots_of_type(h, 1, ptr, 1)).toBe(2); // full count even when the buffer is short
        });
    });

    // @spec NC-ZOO-ABI-005
    test("nz_lowest_dead_slot returns the lowest non-alive slot >= from, or -1", async () => {
        await withHandle(256, (ex, h) => {
            expect(ex.nz_lowest_dead_slot(h, 0)).toBe(0);
            ex.nz_encode_command(h, 1, 0, 0, 1, 0n, 0, 0, 1500, 0, 3, 0, 0);
            expect(ex.nz_ingest(h)).toBe(0);
            expect(ex.nz_lowest_dead_slot(h, 0)).toBe(1);
            expect(ex.nz_lowest_dead_slot(h, 7)).toBe(7);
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
        const gen = probe((ptr, cap) => ex.nz_gen(1n, 64, 8, 4n, 2n, 0, ptr, cap));
        expect(gen.needed % 128).toBe(0);
        const layout = probe((ptr, cap) => ex.nz_layout_json(ptr, cap));
        const rows = JSON.parse(new TextDecoder().decode(bytesAt(ex, layout.ptr, layout.needed)));
        expect(Array.isArray(rows)).toBe(true);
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
