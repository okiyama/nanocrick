// SPIKE (untracked, report only): drives one parity experiment end to end without touching WebGPU itself:
// ref.ts (the nc-zoo wasm module) writes Rust's tables to a stream file, then check.ts workers (WebGPU) are started
// and restarted from the last progress line until the stream is consumed, and the JSON-lines log is summarised.
//   bun ./scripts/spike-gpu/drive.ts --scenario default --ticks 200 --mode onestep --name default-onestep
import { existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";

const arg = (name: string, fallback: string): string => {
    const i = process.argv.indexOf(`--${name}`);
    return i >= 0 && process.argv[i + 1] !== undefined ? process.argv[i + 1]! : fallback;
};
const SCENARIO = arg("scenario", "default");
const TICKS = arg("ticks", "200");
const MODE = arg("mode", "onestep");
const STAGES = arg("stages", MODE === "onestep" ? "1,2a,2b,3" : "3");
const BATCH = arg("batch", MODE === "onestep" ? "4" : "25");
const MAX_BATCHES = arg("max-batches", "4");
const NAME = arg("name", `${SCENARIO}-${MODE}`);
const DIR = arg("dir", "/tmp/claude-1000/-mnt-c-Users-Julian-Projects-nanocrick/7b62b43f-4d6d-412c-846a-0a0beeb1d5ab/scratchpad/spike-gpu");
const FRESH = process.argv.includes("--fresh");
mkdirSync(DIR, { recursive: true });
const stream = `${DIR}/${NAME}.stream`;
const logPath = `${DIR}/${NAME}.jsonl`;
const here = new URL(".", import.meta.url).pathname;
const bun = process.execPath;
const t0 = performance.now();

if (FRESH || !existsSync(stream)) {
    const r = Bun.spawnSync([bun, `${here}ref.ts`, "--scenario", SCENARIO, "--ticks", TICKS, "--mode", MODE, "--to", stream], { stdout: "inherit", stderr: "inherit" });
    if (r.exitCode !== 0) throw new Error(`ref.ts exited ${r.exitCode}`);
    writeFileSync(logPath, "");
}
const refSeconds = (performance.now() - t0) / 1000;
if (!existsSync(logPath)) writeFileSync(logPath, "");

function lines(): Record<string, any>[] {
    return readFileSync(logPath, "utf8")
        .split("\n")
        .filter((l) => l)
        .map((l) => JSON.parse(l));
}

let crashes = 0;
let workers = 0;
for (;;) {
    const ls = lines();
    if (ls.some((l) => l.end)) break;
    const prog = ls.filter((l) => l.progress).at(-1)?.progress ?? { offset: 0, index: 0, resume: -1 };
    if (prog.mismatch) break;
    const args = [bun, `${here}check.ts`, "--from", stream, "--log", logPath, "--offset", String(prog.offset), "--index", String(prog.index), "--batch", BATCH, "--max-batches", MAX_BATCHES, "--stages", STAGES];
    if (MODE === "alone" && prog.offset > 0) args.push("--resume", String(prog.resume));
    workers++;
    const r = Bun.spawnSync(args, { stdout: "pipe", stderr: "pipe" });
    const out = r.stdout.toString();
    if (r.exitCode !== 0) {
        crashes++;
        const err = r.stderr.toString().split("\n").filter((l) => /panic|futex|Error|error|glibc|terminate/.test(l)).slice(0, 2).join(" | ");
        console.error(`worker crashed (exit ${r.exitCode}) at index ${prog.index}: ${err}`);
        if (crashes > 60) throw new Error("too many worker crashes");
        continue;
    }
    if (out.includes("DONE") || out.includes("MISMATCH")) {
        if (out.includes("MISMATCH")) break;
    }
}

// ---- summary ----
const ls = lines();
const end = ls.find((l) => l.end);
const summary: Record<string, unknown> = { name: NAME, scenario: end?.end?.scenario, mode: MODE, adapter: end?.adapter, rust: end?.end };
const gpuMs = ls.filter((l) => l.progress).reduce((s, l) => s + (l.gpu_ms ?? 0), 0);
if (MODE === "onestep") {
    const byPair = new Map<number, Record<string, any>>();
    for (const l of ls) if (l.pair !== undefined) byPair.set(l.pair, l);
    const pairs = [...byPair.values()].sort((a, b) => a.pair - b.pair);
    const stages: Record<string, any> = {};
    for (const st of STAGES.split(",")) {
        const s = { ticks: 0, full: 0, slot_ticks: 0, bad_slot_ticks: 0, deferred_catch_slots: 0, first_mismatch: null as any };
        for (const p of pairs) {
            const r = p.stages[st];
            s.ticks++;
            s.slot_ticks += r.slots;
            s.bad_slot_ticks += r.bad;
            s.deferred_catch_slots += r.deferred;
            if (r.bad === 0) s.full++;
            else if (!s.first_mismatch) s.first_mismatch = { tick: p.t, bad_slots: r.bad, ...r.first };
        }
        stages[st] = s;
    }
    Object.assign(summary, {
        pairs: pairs.length,
        ticks: pairs.length ? `${pairs[0]!.t}..${pairs.at(-1)!.t}` : "",
        boid_catch_events: pairs.reduce((s, p) => s + p.catches, 0),
        boid_deaths: pairs.reduce((s, p) => s + p.deaths, 0),
        stages,
    });
} else {
    const ticks = ls.filter((l) => l.alone !== undefined).sort((a, b) => a.alone - b.alone);
    const firstBad = ticks.find((l) => l.bad > 0);
    const last = ticks.at(-1);
    Object.assign(summary, {
        alone_ticks: ticks.length,
        alone_full_parity_ticks: firstBad ? ticks.indexOf(firstBad) : ticks.length,
        ticks: ticks.length ? `${ticks[0]!.t}..${last!.t}` : "",
        first_mismatch: firstBad ? { tick: firstBad.t, bad_slots: firstBad.bad, ...firstBad.first } : null,
        final_gpu_state_root: last?.gpu_root,
        final_rust_state_root_from_bytes: last?.rust_root,
        final_rust_state_root_module: end?.end?.rust_state_root,
    });
}
Object.assign(summary, {
    workers,
    worker_crashes: crashes,
    gpu_ms_in_batches: Math.round(gpuMs),
    ref_s: +refSeconds.toFixed(1),
    wall_s: +((performance.now() - t0) / 1000).toFixed(1),
    stream_bytes: statSync(stream).size,
});
writeFileSync(`${DIR}/${NAME}.summary.json`, JSON.stringify(summary, null, 1));
console.log(JSON.stringify(summary, null, 1));
