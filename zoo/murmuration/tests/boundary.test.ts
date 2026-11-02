import { describe, expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

// Structural proxies for the page/server boundary of zoo-design.md §8.1: the page's thread holds a mirror and a
// page module, never a simulation; the server holds a simulation, never the DOM or the GPU.
const SRC = join(import.meta.dir, "..", "src");

function sources(dir: string): string[] {
    return readdirSync(dir, { withFileTypes: true, recursive: true })
        .filter((e) => e.isFile() && e.name.endsWith(".ts"))
        .map((e) => join(e.parentPath, e.name));
}

/** Source with comments removed (a comment may name an export). */
function code(file: string): string {
    return readFileSync(file, "utf8").replace(/\/\*[\s\S]*?\*\//g, "").replace(/(^|[^:"'`])\/\/[^\n]*/g, "$1");
}

/** The exports that need no instance: the page module's whole surface, beside the allocator. */
const STATELESS = new Set(["nz_ground_z", "nz_gen", "nz_consts_json", "nz_layout_json", "nz_alloc", "nz_free"]);

export function pageViolations(source: string): string[] {
    const found: string[] = [];
    if (/\bZooModule\b/.test(source)) found.push("ZooModule (an instance with a simulation)");
    if (/\bSimServer\b/.test(source)) found.push("SimServer");
    if (/\bloadModule\b/.test(source)) found.push("loadModule");
    if (/host\/sim-server|host\/sim-worker/.test(source)) found.push("an import of the server");
    for (const name of source.match(/\bnz_[a-z_0-9]+\b/g) ?? []) if (!STATELESS.has(name)) found.push(name);
    return found;
}

export function serverViolations(source: string): string[] {
    const found: string[] = [];
    if (/@dylanebert|typegpu|from\s+["']\.\.\/plugin/.test(source)) found.push("an import of shallot, typegpu or the plugin");
    if (/\b(document|window|navigator|localStorage)\s*\.|\bHTMLElement\b/.test(source)) found.push("a DOM global");
    if (/\bGPU[A-Z]\w*|\bworld\.gpu\b|\bqueue\.writeBuffer\b/.test(source)) found.push("a GPU name");
    return found;
}

describe("the page's thread", () => {
    // @spec NC-ZOO-VIEW-015
    test("the scanner flags what it is meant to forbid", () => {
        expect(pageViolations("m.nz_ingest(h)")).toEqual(["nz_ingest"]);
        expect(pageViolations("const m = await ZooModule.create(8)")).toEqual(["ZooModule (an instance with a simulation)"]);
        expect(pageViolations("new SimServer(exports)")).toEqual(["SimServer"]);
        expect(pageViolations("page.nz_ground_z(0, 0); nz_gen(); nz_consts_json()")).toEqual([]);
        expect(serverViolations("document.createElement('a')")).toEqual(["a DOM global"]);
        expect(serverViolations('import { x } from "@dylanebert/shallot"')).toEqual(["an import of shallot, typegpu or the plugin"]);
    });

    // @spec NC-ZOO-VIEW-015, NC-ZOO-VIEW-016
    test("no file of src/plugin names the instance-taking module class, the server, or an export that takes an instance handle", () => {
        const files = sources(join(SRC, "plugin"));
        expect(files.length).toBeGreaterThan(10);
        for (const file of files) expect({ file, found: pageViolations(code(file)) }).toEqual({ file, found: [] });
    });
});

describe("the sim server", () => {
    // @spec NC-ZOO-VIEW-015
    test("the server, its worker entry, the protocol and the ingress log touch neither shallot, nor the DOM, nor the GPU", () => {
        const files = ["sim-server.ts", "sim-worker.ts", "protocol.ts", "ingress-log.ts"].map((f) => join(SRC, "host", f));
        for (const file of files) expect({ file, found: serverViolations(code(file)) }).toEqual({ file, found: [] });
    });
});
