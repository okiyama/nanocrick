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
        const rows = text
            .split("\n")
            .filter((line) => line.startsWith("|") && !line.startsWith("|--") && line !== header)
            .map((line) => line.split("|").slice(1, -1).map((cell) => cell.trim()));
        expect(rows.length).toBeGreaterThanOrEqual(3);
        const measured = /^[\d,]+(\.\d+)?( \/ [\d,]+(\.\d+)?)?$/;
        for (const row of rows) {
            expect(row[0], "a load cell").toMatch(/\d/);
            for (const cell of row.slice(1, 5)) expect(cell, `${row[0]}: ${cell}`).toMatch(measured); // native, wasm32, two headless columns
        }
        for (const load of ["4,096", "16,384", "64,959"]) expect(rows.some((row) => row[0]!.includes(load)), `a row for ${load}`).toBe(true);
        for (const instrument of ["nc-zoo run", "scripts/bench.ts", "scripts/frame-bench.ts"]) expect(text).toContain(instrument);
        expect(text, "the adapter that rendered the headless frames is named").toMatch(/rendered by \*\*[^*]+\*\*/);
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
