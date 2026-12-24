// does a long-running GPU dispatch crash Dawn/lavapipe under bun?
import { writeSync } from "node:fs";
import { gpuDevice } from "./gpu-tick";
const log = (s: string) => writeSync(2, s + "\n");
const { device } = await gpuDevice();
const iters = Number(process.argv[2] ?? "1000000");
const code = `
@group(0) @binding(0) var<storage, read_write> out: array<u32>;
@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) g: vec3<u32>) {
    var x = g.x;
    for (var k = 0u; k < ${iters}u; k++) { x = x * 1664525u + 1013904223u; }
    out[g.x] = x;
}`;
const module = device.createShaderModule({ code });
const pipe = device.createComputePipeline({ layout: "auto", compute: { module, entryPoint: "main" } });
const buf = device.createBuffer({ size: 8192 * 4, usage: GPUBufferUsage.STORAGE | GPUBufferUsage.COPY_SRC });
const rb = device.createBuffer({ size: 16, usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST });
const bg = device.createBindGroup({ layout: pipe.getBindGroupLayout(0), entries: [{ binding: 0, resource: { buffer: buf } }] });
const t0 = performance.now();
const enc = device.createCommandEncoder();
const pass = enc.beginComputePass(); pass.setPipeline(pipe); pass.setBindGroup(0, bg); pass.dispatchWorkgroups(128); pass.end();
enc.copyBufferToBuffer(buf, 0, rb, 0, 16);
device.queue.submit([enc.finish()]);
if (process.argv[3] === "done") await device.queue.onSubmittedWorkDone();
else if (process.argv[3] === "idle") {
    for (;;) {
        const a = process.cpuUsage();
        Bun.sleepSync(25);
        const d = process.cpuUsage(a);
        if (d.user + d.system < 2000) break;
    }
} else if (process.argv[3]) Bun.sleepSync(Number(process.argv[3]));
await rb.mapAsync(GPUMapMode.READ);
log(`ok iters ${iters}: ${new Uint32Array(rb.getMappedRange().slice(0))[1]} in ${((performance.now() - t0) / 1000).toFixed(2)} s`);
process.exit(0);
