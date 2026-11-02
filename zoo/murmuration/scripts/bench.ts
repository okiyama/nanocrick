// The wasm32 tick timing of the capacity matrix (zoo-design.md §9, zoo/murmuration/RESULTS.md): the module under bun,
// fed its own genesis for the given load, then timed TICKs. Prints one JSON line.
//   bun run ./scripts/bench.ts --boids 4096 --bugs 512 --slots 8192 --ticks 200
// @spec NC-ZOO-CONF-010
import { RECORD_BYTES, Status, TICK_NS, ZooModule } from "../src/sim/module";

function arg(name: string, fallback: number): number {
    const i = process.argv.indexOf(`--${name}`);
    return i >= 0 && process.argv[i + 1] ? Number(process.argv[i + 1]) : fallback;
}

const boids = arg("boids", 4096);
const bugs = arg("bugs", 512);
const slots = arg("slots", 8192);
const ticks = arg("ticks", 200);
const warmup = arg("warmup", 20);

const module = await ZooModule.create(slots);
const genesis = module.gen(7n, slots, boids, bugs, 0n, 40n, true);
if (genesis.length === 0) throw new Error(`the load does not fit: 64 + ${boids} + ${bugs} + 1 > ${slots}`);
const staging = () => new Uint8Array(module.exports.memory.buffer, module.recordPtr(), RECORD_BYTES);
for (let at = 0; at < genesis.length; at += RECORD_BYTES) {
    staging().set(genesis.subarray(at, at + RECORD_BYTES));
    module.ingest();
}
module.audioDrain(1024);

const times: number[] = [];
for (let k = 0; k < warmup + ticks; k++) {
    const tick = module.currentTick();
    module.encodeControl(Status.Tick, tick, tick * TICK_NS);
    const t0 = performance.now();
    const code = module.ingest();
    const dt = performance.now() - t0;
    if (code !== 3) throw new Error(`TICK ${tick} was not processed (code ${code})`);
    if (k >= warmup) times.push(dt);
}
times.sort((a, b) => a - b);
const mean = times.reduce((s, v) => s + v, 0) / times.length;
const at = (q: number) => times[Math.min(times.length - 1, Math.floor(q * times.length))]!;
console.log(
    JSON.stringify({
        boids,
        bugs,
        slots,
        alive: { boids: module.alive(0), predators: module.alive(1), bugs: module.alive(2), trees: module.alive(3) },
        ticks,
        tick_ms: { median: +at(0.5).toFixed(3), p90: +at(0.9).toFixed(3), mean: +mean.toFixed(3), max: +at(1).toFixed(3) },
        runtime: `bun ${process.versions.bun}`,
    }),
);
module.destroy();
