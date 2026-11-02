import { describe, expect, test } from "bun:test";
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { PureModule, ZooModule } from "../src/sim/module";
import { CONSTS } from "../src/sim/consts";
import { exportsOf } from "./helpers";
import { decodeAll } from "./records";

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
    test("generates the startup genesis in the page, with no file: seed 7, 8,192 slots, 4,096 boids and 512 bugs make whole 128-byte records, the same bytes every time, whatever the checkpoint cadence", async () => {
        const page = await PureModule.load();
        const genesis = page.gen(7n, 8192, 4096, 512, 0n, 0n, true);
        expect(genesis.length).toBeGreaterThan(0);
        expect(genesis.length % 128).toBe(0);
        expect(Buffer.compare(page.gen(7n, 8192, 4096, 512, 0n, 0n, true), genesis)).toBe(0);
        expect(Buffer.compare(page.gen(7n, 8192, 4096, 512, 0n, 40n, true), genesis)).toBe(0); // a genesis has no barriers
        expect(Buffer.compare(page.gen(7n, 8192, 4096, 512, 400n, 40n, true), genesis)).toBe(0); // nor a run length
        expect(Buffer.compare(page.gen(8n, 8192, 4096, 512, 0n, 0n, true), genesis)).not.toBe(0); // the seed is in it
    });

    // @spec NC-ZOO-VIEW-014
    test("the generated genesis spawns 28 trees, then the boids, then the bugs, then the harrier, in batches of 256 each followed by its TICK, all for player 1", async () => {
        const page = await PureModule.load();
        const load = { slots: 8192, boids: 4096, bugs: 512 };
        const records = decodeAll(page.gen(7n, load.slots, load.boids, load.bugs, 0n, 0n, true));
        const spawns = records.filter((r) => r.category === 1);
        const ticks = records.filter((r) => r.status === 0xfc);
        const total = CONSTS.N_TREES + load.boids + load.bugs + 1;
        const batches = Math.ceil(total / CONSTS.MAX_COMMANDS_PER_TICK);
        expect(spawns.length).toBe(total);
        expect(ticks.map((t) => t.sequenceId)).toEqual(Array.from({ length: batches }, (_, k) => BigInt(k)));
        expect(records.length).toBe(total + batches);
        expect(records[records.length - 1]!.status).toBe(0xfc); // a genesis ends with its last TICK: no END_OF_STREAM

        const type = (from: number, to: number) => new Set(spawns.slice(from, to).map((r) => r.entityType));
        expect(spawns.slice(0, CONSTS.N_TREES).map((r) => r.domainId)).toEqual(Array.from({ length: CONSTS.N_TREES }, (_, i) => i));
        expect(type(0, CONSTS.N_TREES)).toEqual(new Set([3]));
        const firstBoid = CONSTS.N_TREES;
        const firstBug = firstBoid + load.boids;
        const harrier = firstBug + load.bugs;
        expect(spawns[firstBoid]!.domainId).toBe(CONSTS.STATIC_SLOTS); // the mobile types start at the static region's end
        expect(type(firstBoid, firstBug)).toEqual(new Set([0]));
        expect(type(firstBug, harrier)).toEqual(new Set([2]));
        expect(spawns[harrier]).toMatchObject({ entityType: 1, animState: 1, domainId: CONSTS.STATIC_SLOTS + load.boids + load.bugs });
        for (const s of spawns) expect(s.playerId).toBe(1);
        for (const s of spawns.slice(firstBoid, harrier)) expect(s.animState).toBeLessThan(4); // a species
        expect(new Set(spawns.slice(firstBug, harrier).map((r) => r.animState)).size).toBe(4); // all four bug species
    });

    // @spec NC-ZOO-VIEW-014
    test("the genesis is sized by the load: bugs and boids are as many as asked, and nothing is generated when the entities do not fit", async () => {
        const page = await PureModule.load();
        const sized = (slots: number, boids: number, bugs: number) => {
            const bytes = page.gen(7n, slots, boids, bugs, 0n, 0n, true);
            return { records: bytes.length / 128, spawns: decodeAll(bytes).filter((r) => r.category === 1).length };
        };
        expect(sized(128, 40, 10)).toEqual({ records: 28 + 40 + 10 + 1 + 1, spawns: 28 + 40 + 10 + 1 });
        expect(sized(128, 63, 0).spawns).toBe(28 + 63 + 1); // 64 + 63 + 0 + 1 = 128: the last load that fits
        expect(page.gen(7n, 128, 64, 0, 0n, 0n, true).length).toBe(0); // one too many
        expect(page.gen(7n, 128, 100, 0, 0n, 0n, true).length).toBe(0);
        expect(page.gen(7n, 4096, 4000, 40, 0n, 0n, true).length).toBe(0); // 64 + 4000 + 40 + 1 > 4096
        // the largest load 65,536 slots allow: 64,959 boids and 512 bugs
        expect(page.gen(7n, 65536, 64959, 512, 0n, 0n, true).length).toBeGreaterThan(0);
        expect(page.gen(7n, 65536, 64960, 512, 0n, 0n, true).length).toBe(0);
    });
});

/** Every file under `dir`, recursively. */
function walk(dir: string): string[] {
    return readdirSync(dir).flatMap((name) => {
        const path = `${dir}/${name}`;
        return statSync(path).isDirectory() ? walk(path) : [path];
    });
}

describe("the page holds no genesis file", () => {
    const root = `${import.meta.dir}/..`;

    // @spec NC-ZOO-VIEW-006, NC-ZOO-VIEW-014
    test("public/genesis.bin and the script that wrote it are gone: the page generates its genesis with the page module", () => {
        expect(existsSync(`${root}/public/genesis.bin`)).toBe(false);
        expect(existsSync(`${root}/scripts/gen-genesis.ts`)).toBe(false);
    });

    // @spec NC-ZOO-VIEW-006, NC-ZOO-VIEW-014
    test("nothing in the sources, the page, the build scripts or package.json names the genesis file, its generator script or the gen:genesis script", () => {
        const files = [
            ...walk(`${root}/src`).filter((f) => !f.endsWith("nc_zoo.wasm.ts")),
            ...walk(`${root}/scripts`),
            `${root}/index.html`,
            `${root}/package.json`,
            `${root}/vite.config.ts`,
        ];
        expect(files.length).toBeGreaterThan(20);
        const offenders = files.filter((file) => /genesis\.bin|gen-genesis|gen:genesis/.test(readFileSync(file, "utf8")));
        expect(offenders.map((f) => f.slice(root.length + 1))).toEqual([]);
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
