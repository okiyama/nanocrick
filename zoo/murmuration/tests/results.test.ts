import { describe, expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

const root = join(import.meta.dir, "..");
const results = join(root, "RESULTS.md");
const specs = join(root, "..", "..", "docs", "intent", "zoo", "zoo-specs.md");

describe("the capacity matrix", () => {
    // @spec NC-ZOO-CONF-010
    test("RESULTS.md exists, declares its platform and holds a row per measured load with the three instruments' columns", () => {
        expect(existsSync(results)).toBe(true);
        const text = readFileSync(results, "utf8");
        expect(text).toMatch(/^\*\*Platform\.\*\*/m);
        expect(text).toMatch(/WSL2|native Linux/);
        const header = text.split("\n").find((line) => /^\| *Load/.test(line));
        expect(header, "the matrix header row").toBeDefined();
        for (const column of ["native tick", "wasm32 tick", "headless frame", "browser"]) expect(header!.toLowerCase()).toContain(column);
        const rows = text.split("\n").filter((line) => /^\| *`?\d/.test(line) || /^\| *default/.test(line));
        expect(rows.length).toBeGreaterThanOrEqual(3);
        for (const load of ["4,096", "16,384", "65,536"]) expect(text, `a row for ${load}`).toMatch(new RegExp(`^\\|[^\\n]*${load.replace(",", ",?")}`, "m"));
        for (const instrument of ["nc-zoo run", "scripts/bench.ts", "scripts/frame-bench.ts"]) expect(text).toContain(instrument);
    });

    // @spec NC-ZOO-CONF-010
    test("no EARS line of zoo-specs.md states a frame rate or a tick time", () => {
        const lines = readFileSync(specs, "utf8")
            .split("\n")
            .filter((line) => /^- \[[ xD]\] \*\*NC-ZOO-/.test(line));
        expect(lines.length).toBeGreaterThan(100);
        for (const line of lines) {
            expect(line, line.slice(0, 40)).not.toMatch(/\d(\.\d+)?\s*(ms|milliseconds)\b/);
            expect(line, line.slice(0, 40)).not.toMatch(/\d\s*(fps|frames\/s)\b/i);
            expect(line, line.slice(0, 40)).not.toMatch(/\d(\.\d+)?\s*(µs|us|ns)\s+per\s+tick/);
        }
    });
});
