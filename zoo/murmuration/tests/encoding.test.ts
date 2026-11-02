import { describe, expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

// Structural proxy for "no TypeScript code writes WireRecord fields or computes a record CRC":
// the exhibit's hand-written sources must contain no DataView integer writer, no 128-byte record
// buffer allocation and no CRC. It cannot see an index assignment into the staging view
// (record()[22] = ...); that is covered by review. Tests may build records (the clock test's double, the
// ingress-log test's CHECKPOINT records); the scan covers src/ only.
const WRITERS = /\.set(Big)?(Int|Uint)(8|16|32|64)\s*\(/;
const RECORD_BUFFERS = /new\s+(Uint8Array|ArrayBuffer|Buffer)\s*\(\s*(128|RECORD_BYTES)\s*\)|Buffer\.alloc\s*\(\s*128\s*\)/;
const CRC = /crc[-_ ]?32/i;

export function violations(source: string): string[] {
    const found: string[] = [];
    if (WRITERS.test(source)) found.push("DataView integer writer");
    if (RECORD_BUFFERS.test(source)) found.push("128-byte record buffer");
    if (CRC.test(source)) found.push("crc32");
    return found;
}

const GENERATED = new Set(["nc_zoo.wasm.ts", "layout.ts", "consts.ts"]);
function sources(dir: string): string[] {
    return readdirSync(dir, { withFileTypes: true, recursive: true })
        .filter((e) => e.isFile() && e.name.endsWith(".ts") && !GENERATED.has(e.name))
        .map((e) => join(e.parentPath, e.name));
}

describe("no TypeScript record encoding", () => {
    // @spec NC-ZOO-VIEW-002, NC-ZOO-VIEW-016
    test("the scanner flags the constructs it is meant to forbid", () => {
        expect(violations("const v = new DataView(buf); v.setUint32(40, crc, true)")).toEqual(["DataView integer writer"]);
        expect(violations("v.setBigUint64(0, 1n)")).toEqual(["DataView integer writer"]);
        expect(violations("const r = new Uint8Array(128)")).toEqual(["128-byte record buffer"]);
        expect(violations("function crc32(b) {}")).toEqual(["crc32"]);
        expect(violations("const x = module.record().set(bytes)")).toEqual([]);
    });

    // @spec NC-ZOO-VIEW-002
    test("src/plugin, src/host and src/sim contain no WireRecord field writer or CRC", () => {
        const dir = join(import.meta.dir, "..", "src");
        const files = [...sources(join(dir, "plugin")), ...sources(join(dir, "host")), ...sources(join(dir, "sim"))];
        expect(files.length).toBeGreaterThan(0);
        for (const file of files) expect({ file, found: violations(readFileSync(file, "utf8")) }).toEqual({ file, found: [] });
    });
});
