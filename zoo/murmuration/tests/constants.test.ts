import { describe, expect, test } from "bun:test";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { CONSTS } from "../src/sim/consts";

// Structural proxy for "the page holds no hand-written copy of a rule constant or of the hill formula"
// (NC-ZOO-VIEW-006): the rule constants W, Z_MAX, H_HILL, R_HILL, Z_AIR, Z_CRUISE and the hill's 2^30 divisor
// reach the page only through src/sim/consts.ts (from nz_consts_json) and nz_ground_z.
const FORBIDDEN: [string, RegExp][] = [
    ["W / Z_MAX = 2^24 um", /16_?777_?216|16\.777|2\s*\*\*\s*24|1\s*<<\s*24/],
    ["H_HILL = 2^22 um", /4_?194_?304|4\.194|2\s*\*\*\s*22|1\s*<<\s*22/],
    ["R_HILL / Z_AIR = 2^23 um", /8_?388_?608|8\.388|2\s*\*\*\s*23|1\s*<<\s*23/],
    ["Z_CRUISE = 11 * 2^20 um", /11_?534_?336|11\s*\*\s*2\s*\*\*\s*20/],
    ["the hill divisor 2^30", /1_?073_?741_?824|2\s*\*\*\s*30|1\s*<<\s*30/],
    ["TICK_NS = 50,000,000 ns", /50_?000_?000/],
];

export function copies(source: string): string[] {
    return FORBIDDEN.filter(([, pattern]) => pattern.test(source)).map(([name]) => name);
}

const GENERATED = new Set(["nc_zoo.wasm.ts", "layout.ts", "consts.ts"]);
function sources(dir: string): string[] {
    return readdirSync(dir, { withFileTypes: true, recursive: true })
        .filter((e) => e.isFile() && e.name.endsWith(".ts") && !GENERATED.has(e.name))
        .map((e) => join(e.parentPath, e.name));
}

describe("no hand-written rule constants", () => {
    // @spec NC-ZOO-VIEW-006
    test("the scanner flags the constructs it is meant to forbid", () => {
        expect(copies("const W = 16_777_216;")).toEqual(["W / Z_MAX = 2^24 um"]);
        expect(copies("const HALF = 16.777216")).toEqual(["W / Z_MAX = 2^24 um"]);
        expect(copies("const H = 1 << 22")).toEqual(["H_HILL = 2^22 um"]);
        expect(copies("(h * q) / 2 ** 30")).toEqual(["the hill divisor 2^30"]);
        expect(copies("const TICK_NS = 50_000_000n;")).toEqual(["TICK_NS = 50,000,000 ns"]);
        expect(copies("const slots = 8192")).toEqual([]);
    });

    // @spec NC-ZOO-VIEW-006
    test("src/plugin, src/host and the wrapper in src/sim copy no rule constant, tick period or hill formula", () => {
        const dir = join(import.meta.dir, "..", "src");
        const files = [...sources(join(dir, "plugin")), ...sources(join(dir, "host")), join(dir, "sim", "module.ts")];
        expect(files.length).toBeGreaterThan(3);
        for (const file of files) expect({ file, found: copies(readFileSync(file, "utf8")) }).toEqual({ file, found: [] });
    });
});

describe("zoo/sim dependencies", () => {
    // @spec NC-ZOO-VIEW-006
    test("zoo/sim depends on no first-party crate outside libraries/", () => {
        const manifest = join(import.meta.dir, "..", "..", "sim", "Cargo.toml");
        expect(existsSync(manifest)).toBe(true);
        const paths = [...readFileSync(manifest, "utf8").matchAll(/^[\w-]+\s*=\s*\{[^}]*\bpath\s*=\s*"([^"]+)"/gm)].map((m) => m[1]!); // dependency tables only, not [[bin]] path
        expect(paths.length).toBeGreaterThan(0);
        for (const path of paths) expect(path, path).toMatch(/(^|\/)libraries\//);
    });
});

describe("generated constants", () => {
    // @spec NC-ZOO-VIEW-006
    test("src/sim/consts.ts carries the home and speed constants of the module and none of the beacon and attractor names of the alternatives §11 rejects", () => {
        for (const name of ["R_HOME", "V_CRUISE", "K_SPEED", "K_HOME", "B_XY", "B_Z", "P_BX", "P_BY", "P_BZ"])
            expect(CONSTS, name).toHaveProperty(name);
        for (const name of ["R_BEACON", "K_BEACON", "K_ATTRACT", "A_X", "A_Y", "A_Z", "P_AX", "P_AY", "P_AZ"])
            expect(CONSTS, name).not.toHaveProperty(name);
    });
});
