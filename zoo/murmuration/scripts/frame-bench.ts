// The headless frame timing of the capacity matrix (zoo-design.md §9, zoo/murmuration/RESULTS.md): the exhibit opened
// through the same-thread channel with a 1920x1080 capture texture on its camera, run frame by frame at 60 frames per
// presentation second, each frame timed from the start of `world.step` to the GPU queue's completion. The same-thread
// channel runs the sim tick inside every third frame (the browser runs it in a worker), so the frames are reported in
// two groups: those in which a sim tick ran and those in which none did. Prints one JSON line.
// Run with the test preload, which makes shallot and the exhibit share one TypeGPU:
//   bun --preload ./tests/preload.ts ./scripts/frame-bench.ts --boids 4096 --bugs 512 --slots 8192 --frames 180
// @spec NC-ZOO-CONF-010
import { Camera, type Plugin } from "@dylanebert/shallot";
import { attachTexture, RenderingPlugin } from "@dylanebert/shallot/rendering";
import { openGpuApp } from "@dylanebert/shallot/testing/gpu";
import { MurmurationConfig, MurmurationPlugin } from "../src/plugin";
import { ZooHost } from "../src/plugin/host";
import type { DirectChannel } from "../src/host/channel";

function arg(name: string, fallback: number): number {
    const i = process.argv.indexOf(`--${name}`);
    return i >= 0 && process.argv[i + 1] ? Number(process.argv[i + 1]) : fallback;
}

const boids = arg("boids", 4096);
const bugs = arg("bugs", 512);
const slots = arg("slots", 8192);
const frames = arg("frames", 180);
const warmup = arg("warmup", 90);
const width = arg("width", 1920);
const height = arg("height", 1080);

const Capture: Plugin = {
    name: "MurmurationBenchCapture",
    dependencies: [RenderingPlugin, MurmurationPlugin],
    initialize(world) {
        attachTexture(world, world.only([Camera]), { width, height });
    },
};

const app = await openGpuApp({
    plugins: [MurmurationPlugin, Capture],
    setup: (world) => {
        const config = world.resource(MurmurationConfig);
        config.host = "direct";
        config.slotCount = slots;
        config.boids = boids;
        config.bugs = bugs;
    },
});
const world = app.world;
const host = world.resource(ZooHost);
const device = world.gpu.device;
const stats = () => (host.channel as DirectChannel | undefined)?.server.module;

const tickFrames: number[] = [];
const plainFrames: number[] = [];
let lastTick = -1;
for (let k = 0; k < warmup + frames; k++) {
    const t0 = performance.now();
    world.step(1 / 60);
    await device.queue.onSubmittedWorkDone();
    const dt = performance.now() - t0;
    const tick = Number(stats()?.currentTick() ?? -1);
    const ticked = tick !== lastTick;
    lastTick = tick;
    if (k >= warmup) (ticked ? tickFrames : plainFrames).push(dt);
}

function summary(times: number[]) {
    if (times.length === 0) return undefined;
    const sorted = [...times].sort((a, b) => a - b);
    const at = (q: number) => sorted[Math.min(sorted.length - 1, Math.floor(q * sorted.length))]!;
    const mean = sorted.reduce((s, v) => s + v, 0) / sorted.length;
    return { n: sorted.length, median: +at(0.5).toFixed(3), p90: +at(0.9).toFixed(3), mean: +mean.toFixed(3), max: +at(1).toFixed(3) };
}

const module = stats();
console.log(
    JSON.stringify({
        boids,
        bugs,
        slots,
        alive: module ? { boids: module.alive(0), predators: module.alive(1), bugs: module.alive(2), trees: module.alive(3) } : undefined,
        texture: `${width}x${height}`,
        frames,
        frame_ms: { with_tick: summary(tickFrames), without_tick: summary(plainFrames), all: summary([...tickFrames, ...plainFrames]) },
        adapter: world.gpu.adapter.identity,
        runtime: `bun ${process.versions.bun}`,
    }),
);
app.dispose();
