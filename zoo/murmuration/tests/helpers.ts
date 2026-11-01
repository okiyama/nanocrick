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
