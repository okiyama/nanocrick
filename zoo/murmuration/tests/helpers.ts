import { readFileSync } from "node:fs";
import { loadModule, type ZooExports } from "../src/sim/module";

let cached: Promise<ZooExports> | undefined;

/** The raw exports of one shared module instance (each test creates and destroys its own handle). */
export function exportsOf(): Promise<ZooExports> {
    cached ??= loadModule().then((i) => i.exports as unknown as ZooExports);
    return cached;
}

/** `nz_create(slotCount)`, run `fn`, `nz_destroy`. */
export async function withHandle<T>(
    slotCount: number,
    fn: (ex: ZooExports, h: number) => T | Promise<T>,
): Promise<T> {
    const ex = await exportsOf();
    const h = ex.nz_create(slotCount);
    if (h === 0) throw new Error(`nz_create(${slotCount}) returned 0`);
    try {
        return await fn(ex, h);
    } finally {
        ex.nz_destroy(h);
    }
}

/** A fresh view over the current memory buffer (rebuilt per call, as the ABI requires). */
export function bytesAt(ex: ZooExports, ptr: number, len: number): Uint8Array {
    return new Uint8Array(ex.memory.buffer, ptr, len);
}

export function sha256Hex(bytes: Uint8Array): string {
    return new Bun.CryptoHasher("sha256").update(bytes).digest("hex");
}

export const TICK_NS = 50_000_000n;
export const STATUS = { TICK: 0xfc, EOS: 0xfe, CHECKPOINT: 0xff, POISON: 0xee } as const;

/** The rule constants of `nz_consts_json` (micrometres, mm/s, counts), decoded. */
export interface Consts {
    W: number;
    Z_MAX: number;
    H_HILL: number;
    R_HILL: number;
    V_MAX: number;
    VP_MAX: number;
    Z_CRUISE: number;
    Z_AIR: number;
    STATIC_SLOTS: number;
    N_TREES: number;
    TICK_NS: number;
}

/**
 * Fail with a clear message when the wasm module predates the three-dimensional ABI (NC-ZOO-ABI-001): a
 * missing `nz_ground_z` / `nz_consts_json`, or a changed arity of `nz_encode_command` (15) / `nz_entity_near` (4).
 */
export function requireThreeD(ex: ZooExports): void {
    const raw = ex as unknown as Record<string, unknown>;
    const problems: string[] = [];
    for (const name of ["nz_ground_z", "nz_consts_json"]) if (typeof raw[name] !== "function") problems.push(`missing export ${name}`);
    for (const [name, arity] of [["nz_encode_command", 15], ["nz_entity_near", 4]] as const) {
        const fn = raw[name] as Function | undefined;
        if (fn && fn.length !== arity) problems.push(`${name} takes ${fn.length} parameters, expected ${arity}`);
    }
    if (problems.length > 0)
        throw new Error(
            `the wasm module lacks the three-dimensional ABI (NC-ZOO-ABI-001; run \`bun run build:sim\` once the crate is revised): ${problems.join("; ")}`,
        );
}

/** `requireThreeD` on the shared module instance. */
export async function need3D(): Promise<ZooExports> {
    const ex = await exportsOf();
    requireThreeD(ex);
    return ex;
}

/** Run a two-call `(ptr, cap) -> needed` export and return its bytes. */
export function lengthPrefixed(ex: ZooExports, call: (ptr: number, cap: number) => number): Uint8Array {
    const needed = call(0, 0);
    const ptr = ex.nz_alloc(Math.max(needed, 1));
    const written = call(ptr, needed);
    return bytesAt(ex, ptr, written).slice();
}

/** The decoded `nz_consts_json` (requires the 3D module). */
export function readConsts(ex: ZooExports): Consts {
    return JSON.parse(new TextDecoder().decode(lengthPrefixed(ex, (p, c) => ex.nz_consts_json(p, c)))) as Consts;
}

/** `need3D` plus the flock-statistics export (NC-ZOO-ABI-005); fails with a clear message when the module predates it. */
export async function needFlockStats(): Promise<ZooExports> {
    const ex = await need3D();
    if (typeof (ex as unknown as Record<string, unknown>).nz_flock_stats !== "function")
        throw new Error("the wasm module lacks nz_flock_stats (NC-ZOO-ABI-005; run `bun run build:sim` once the crate exports it)");
    return ex;
}

/** The startup genesis stream (`public/genesis.bin`: seed 7, 8,192 slots, 4,096 boids), the exhibit's default. */
export function genesisBytes(): Uint8Array<ArrayBuffer> {
    return new Uint8Array(readFileSync(`${import.meta.dir}/../public/genesis.bin`));
}
