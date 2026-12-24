// many small submit + idle-wait + map round trips in one process
import { writeSync } from "node:fs";
import { gpuDevice, waitIdle, keepAlive } from "./gpu-tick";
const log = (s: string) => writeSync(2, s + "\n");
const { device } = await gpuDevice();
const iters = Number(process.argv[2] ?? "1000");
const rounds = Number(process.argv[3] ?? "50");
const mode = process.argv[4] ?? "idle";
const code = `
@group(0) @binding(0) var<storage, read_write> out: array<u32>;
@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) g: vec3<u32>) {
    var x = g.x + out[g.x];
    for (var k = 0u; k < ${iters}u; k++) { x = x * 1664525u + 1013904223u; }
    out[g.x] = x;
}`;
const module = device.createShaderModule({ code });
const pipe = device.createComputePipeline({ layout: "auto", compute: { module, entryPoint: "main" } });
const buf = device.createBuffer({ size: 8192 * 4, usage: GPUBufferUsage.STORAGE | GPUBufferUsage.COPY_SRC });
const rb = device.createBuffer({ size: 16, usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST });
const bg = device.createBindGroup({ layout: pipe.getBindGroupLayout(0), entries: [{ binding: 0, resource: { buffer: buf } }] });
for (let r = 0; r < rounds; r++) {
    const enc = device.createCommandEncoder();
    const pass = enc.beginComputePass(); pass.setPipeline(pipe); pass.setBindGroup(0, bg); pass.dispatchWorkgroups(128); pass.end();
    enc.copyBufferToBuffer(buf, 0, rb, 0, 16);
    const cb = enc.finish();
    keepAlive.push(enc, pass, cb);
    device.queue.submit([cb]);
    if (mode === "idle") waitIdle();
    await rb.mapAsync(GPUMapMode.READ);
    const v = new Uint32Array(rb.getMappedRange().slice(0))[1];
    rb.unmap();
    log(`round ${r} ${v}`);
}
log("done");
process.exit(0);
