import { describe, expect, test } from "bun:test";
import { PureModule, ZooModule } from "../src/sim/module";
import { exportsOf, genesisBytes } from "./helpers";

describe("the page module", () => {
    // @spec NC-ZOO-VIEW-015
    test("is an instance of the wasm module with no simulation: it offers the stateless exports and nothing that takes a handle", async () => {
        const page = await PureModule.load();
        expect(page).not.toBeInstanceOf(ZooModule);
        expect("handle" in page).toBe(false);
        for (const name of ["ingest", "table", "currentTick", "encodeCommand", "record", "restore", "image", "destroy", "alive"])
            expect((page as unknown as Record<string, unknown>)[name], name).toBeUndefined();
        for (const name of ["groundZ", "gen", "constsJson", "layoutJson"])
            expect(typeof (page as unknown as Record<string, unknown>)[name], name).toBe("function");
    });

    // @spec NC-ZOO-VIEW-016
    test("answers the ground height, the rule constants and the layout from the module, with no TypeScript copy of a formula", async () => {
        const page = await PureModule.load();
        const ex = await exportsOf();
        for (const [x, y] of [[0, 0], [1_000_000, -2_000_000], [8_388_608, 0], [16_000_000, 16_000_000]] as const)
            expect(page.groundZ(x, y)).toBe(ex.nz_ground_z(x, y));
        expect(page.groundZ(0, 0)).toBeGreaterThan(0); // the summit
        const consts = JSON.parse(page.constsJson()) as Record<string, number>;
        expect(consts.W).toBe(16_777_216);
        expect(consts.STATIC_SLOTS).toBe(64);
        const layout = JSON.parse(page.layoutJson()) as { record: string; field: string; offset: number; size: number }[];
        expect(layout.some((row) => row.record === "NC-STATE-SLOT" && row.field.startsWith("SSE-"))).toBe(true);
    });

    // @spec NC-ZOO-VIEW-014
    test("generates the genesis bytes of public/genesis.bin (seed 7, 8,192 slots, 4,096 boids, 512 bugs)", async () => {
        const page = await PureModule.load();
        expect(Buffer.compare(page.gen(7n, 8192, 4096, 512, 0n, 40n, true), genesisBytes())).toBe(0);
        // the entities must fit: 64 + boids + bugs + 1 <= slots, else nothing is generated
        expect(page.gen(7n, 128, 100, 0, 0n, 40n, true).length).toBe(0);
    });
});

describe("ZooModule.fromExports", () => {
    // @spec NC-ZOO-VIEW-015
    test("is nz_create on loaded exports: a module for a slot count the simulation accepts, undefined for one it refuses", async () => {
        const ex = await exportsOf();
        expect(ZooModule.fromExports(ex, 0)).toBeUndefined();
        expect(ZooModule.fromExports(ex, 65_537)).toBeUndefined();
        const m = ZooModule.fromExports(ex, 128);
        try {
            expect(m).toBeInstanceOf(ZooModule);
            expect(m!.slotCount).toBe(128);
            expect(m!.currentTick()).toBe(0n);
        } finally {
            m?.destroy();
        }
    });
});
