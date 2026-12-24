import { writeSync } from "node:fs";
import { gpuDevice } from "./gpu-tick";
const log = (s: string) => writeSync(2, s + "\n");
const { device } = await gpuDevice();
const variant = process.argv[2] ?? "while";
const body = variant === "while" ? `
fn lower_bound(x: u32) -> u32 {
    var lo = 0u;
    var hi = arrayLength(&keys);
    while (lo < hi) {
        let mid = (lo + hi) >> 1u;
        if (keys[mid] < x) { lo = mid + 1u; } else { hi = mid; }
    }
    return lo;
}` : `
fn lower_bound(x: u32) -> u32 {
    var lo = 0u;
    var len = arrayLength(&keys);
    for (var it = 0u; it < 17u; it++) {
        if (len == 0u) { break; }
        let half = len >> 1u;
        let mid = lo + half;
        if (keys[mid] < x) { lo = mid + 1u; len = len - half - 1u; } else { len = half; }
    }
    return lo;
}`;
const code = `
@group(0) @binding(0) var<storage, read_write> keys: array<u32>;
@group(0) @binding(1) var<storage, read_write> starts: array<u32>;
${body}
@compute @workgroup_size(${process.argv[3] ?? "256"})
fn main(@builtin(global_invocation_id) g: vec3<u32>) {
    let e = g.x;
    if (e >= 33797u) { return; }
    starts[e] = lower_bound(e << 16u);
}`;
const module = device.createShaderModule({ code });
const pipe = device.createComputePipeline({ layout: "auto", compute: { module, entryPoint: "main" } });
const keys = device.createBuffer({ size: 8192 * 4, usage: GPUBufferUsage.STORAGE | GPUBufferUsage.COPY_DST });
const k = new Uint32Array(8192); for (let i = 0; i < 8192; i++) k[i] = i * 1000;
device.queue.writeBuffer(keys, 0, k);
const starts = device.createBuffer({ size: 33797 * 4, usage: GPUBufferUsage.STORAGE | GPUBufferUsage.COPY_SRC });
const rb = device.createBuffer({ size: 33797 * 4, usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST });
const bg = device.createBindGroup({ layout: pipe.getBindGroupLayout(0), entries: [{ binding: 0, resource: { buffer: keys } }, { binding: 1, resource: { buffer: starts } }] });
const enc = device.createCommandEncoder();
const pass = enc.beginComputePass(); pass.setPipeline(pipe); pass.setBindGroup(0, bg); pass.dispatchWorkgroups(Math.ceil(33797 / Number(process.argv[3] ?? "256"))); pass.end();
enc.copyBufferToBuffer(starts, 0, rb, 0, 33797 * 4);
device.queue.submit([enc.finish()]);
await rb.mapAsync(GPUMapMode.READ);
const r = new Uint32Array(rb.getMappedRange().slice(0));
log(`ok ${variant}: ${r[0]} ${r[1]} ${r[100]} ${r[33796]}`);
process.exit(0);
