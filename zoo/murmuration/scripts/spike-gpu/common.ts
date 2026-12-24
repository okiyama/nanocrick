// SPIKE (untracked, report only): helpers shared by ./ref.ts (the Rust module side) and ./check.ts (the GPU side).
// The two sides run in separate processes: Dawn on llvmpipe crashes this process when the JSC wasm module of nc-zoo
// is instantiated in it, so the reference streams its tables through a FIFO.
import { createHash } from "node:crypto";
import { readSync, writeSync } from "node:fs";

export const FIELDS: [string, number, number][] = [
    ["pos_x_um", 0, 4],
    ["pos_y_um", 4, 4],
    ["vel_x_mm_s", 8, 4],
    ["vel_y_mm_s", 12, 4],
    ["rotation_mrad", 16, 4],
    ["health", 20, 4],
    ["entity_type", 24, 2],
    ["anim_state", 26, 2],
    ["state_flags", 28, 4],
    ["owner_player_id", 32, 4],
    ["last_ability_tick", 36, 4],
    ["pos_z_um", 40, 4],
    ["vel_z_mm_s", 44, 4],
    ["reserved", 48, 16],
];
const TYPE_NAMES = ["boid", "predator", "bug", "tree"];

function fieldValue(t: Uint8Array, slot: number, off: number, size: number): string {
    const dv = new DataView(t.buffer, t.byteOffset + slot * 64 + off, size);
    if (size === 4) return String(dv.getInt32(0, true));
    if (size === 2) return String(dv.getUint16(0, true));
    return Array.from(new Uint8Array(t.buffer, t.byteOffset + slot * 64 + off, size), (b) => b.toString(16).padStart(2, "0")).join("");
}
const typeOf = (t: Uint8Array, s: number) => t[s * 64 + 24]! | (t[s * 64 + 25]! << 8);
const aliveIn = (t: Uint8Array, s: number) => (t[s * 64 + 28]! & 1) !== 0;
const i32At = (t: Uint8Array, s: number, off: number) => new DataView(t.buffer, t.byteOffset + s * 64 + off, 4).getInt32(0, true);

export interface Mismatch {
    slot: number;
    type: string;
    field: string;
    gpu: string;
    rust: string;
    input: string;
}
interface StageResult {
    slots: number;
    bad: number;
    deferred: number;
    first?: Mismatch;
}

/**
 * Compare the slots selected by `types` (alive in the input, of those entity types; all slots when `types` is null).
 * In the per-type stages the catch of step 4 is not run, so a boid that Rust's step 4 touched (health changed or
 * HIT_FLASH set in Rust's output) is compared without its health and state_flags words ("deferred" to stage 3).
 */
export function compare(gpu: Uint8Array, rust: Uint8Array, input: Uint8Array, types: number[] | null): StageResult {
    const n = rust.length / 64;
    const r: StageResult = { slots: 0, bad: 0, deferred: 0 };
    for (let s = 0; s < n; s++) {
        if (types !== null && (!aliveIn(input, s) || !types.includes(typeOf(input, s)))) continue;
        r.slots++;
        let skip = (_: number) => false;
        if (types !== null && typeOf(input, s) === 0 && (i32At(rust, s, 20) !== i32At(input, s, 20) || (rust[s * 64 + 28]! & 4) !== 0)) {
            r.deferred++;
            skip = (b: number) => (b >= 20 && b < 24) || (b >= 28 && b < 32);
        }
        let badSlot = false;
        for (let b = 0; b < 64; b++) {
            if (skip(b)) continue;
            if (gpu[s * 64 + b] !== rust[s * 64 + b]) {
                badSlot = true;
                if (!r.first) {
                    const f = FIELDS.find(([, off, size]) => b >= off && b < off + size)!;
                    r.first = {
                        slot: s,
                        type: TYPE_NAMES[typeOf(input, s)] ?? String(typeOf(input, s)),
                        field: f[0],
                        gpu: fieldValue(gpu, s, f[1], f[2]),
                        rust: fieldValue(rust, s, f[1], f[2]),
                        input: fieldValue(input, s, f[1], f[2]),
                    };
                }
                break;
            }
        }
        if (badSlot) r.bad++;
    }
    return r;
}

export function merkleRoot(table: Uint8Array): string {
    const leaves: Buffer[] = [];
    for (let at = 0; at < table.length; at += 65536) {
        leaves.push(createHash("sha256").update(Buffer.from([0])).update(table.subarray(at, Math.min(at + 65536, table.length))).digest());
    }
    const h = createHash("sha256").update(Buffer.from([1]));
    for (const l of leaves) h.update(l);
    return h.digest("hex");
}

export const hex = (b: Uint8Array) => Buffer.from(b).toString("hex");
export { typeOf, aliveIn, i32At };

/** Stream records: [kind u32, len u32, t_lo u32, t_hi u32] then the payload. */
export const K_PAIR = 1; // payload: input table, expected table (len bytes each)
export const K_START = 2; // payload: the table handed to the GPU (alone mode)
export const K_EXPECT = 3; // payload: Rust's table after tick t (alone mode)
export const K_END = 9; // payload: JSON metadata (len bytes)

export function writeRecord(fd: number, kind: number, t: bigint, ...payload: Uint8Array[]): void {
    const len = payload.length ? payload[0]!.length : 0;
    const h = new Uint32Array([kind, len, Number(t & 0xffffffffn), Number(t >> 32n)]);
    writeAll(fd, new Uint8Array(h.buffer));
    for (const p of payload) writeAll(fd, p);
}
function writeAll(fd: number, b: Uint8Array): void {
    let at = 0;
    while (at < b.length) at += writeSync(fd, b, at, b.length - at);
}
export function readExact(fd: number, n: number): Uint8Array {
    const out = new Uint8Array(n);
    let at = 0;
    while (at < n) {
        const got = readSync(fd, out, at, n - at, null);
        if (got === 0) throw new Error(`stream ended after ${at} of ${n} bytes`);
        at += got;
    }
    return out;
}
export function readHeader(fd: number): { kind: number; len: number; t: bigint } {
    const h = new Uint32Array(readExact(fd, 16).buffer);
    return { kind: h[0]!, len: h[1]!, t: BigInt(h[2]!) | (BigInt(h[3]!) << 32n) };
}
