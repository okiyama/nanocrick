// dispatch a single entry point of tick.wgsl through the explicit layout
import { readFileSync, writeSync } from "node:fs";
import { gpuDevice } from "./gpu-tick";
const log = (s: string) => writeSync(2, s + "\n");
const { device } = await gpuDevice();
const ep = process.argv[2] ?? "build_starts";
const auto = process.argv[3] === "auto";
const code = readFileSync(new URL("./tick.wgsl", import.meta.url).pathname, "utf8");
const module = device.createShaderModule({ code });
const ro = { type: "read-only-storage" as const }, rw = { type: "storage" as const };
const layout = device.createBindGroupLayout({ entries: [
  { binding: 0, visibility: GPUShaderStage.COMPUTE, buffer: ro },
  { binding: 1, visibility: GPUShaderStage.COMPUTE, buffer: rw },
  { binding: 2, visibility: GPUShaderStage.COMPUTE, buffer: rw },
  { binding: 3, visibility: GPUShaderStage.COMPUTE, buffer: rw },
  { binding: 4, visibility: GPUShaderStage.COMPUTE, buffer: rw },
  { binding: 5, visibility: GPUShaderStage.COMPUTE, buffer: { type: "uniform", hasDynamicOffset: true, minBindingSize: 8 } },
]});
const pipe = device.createComputePipeline({ layout: auto ? "auto" : device.createPipelineLayout({ bindGroupLayouts: [layout] }), compute: { module, entryPoint: ep } });
const S = GPUBufferUsage.STORAGE | GPUBufferUsage.COPY_SRC | GPUBufferUsage.COPY_DST;
const bufs = [8192 * 64, 8192 * 64, 8192 * 4, 33797 * 4, 80].map((size) => device.createBuffer({ size, usage: S }));
const uni = device.createBuffer({ size: 512, usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST });
const c = new Uint32Array(8); c[0] = 19; c[2] = 31; c[3] = 8192; c[4] = 8192;
device.queue.writeBuffer(bufs[4]!, 0, c);
const k = new Uint32Array(8192); for (let i = 0; i < 8192; i++) k[i] = i * 1000;
device.queue.writeBuffer(bufs[2]!, 0, k);
let bg;
if (auto) {
  const bgl = pipe.getBindGroupLayout(0);
  bg = device.createBindGroup({ layout: bgl, entries: [{ binding: 2, resource: { buffer: bufs[2]! } }, { binding: 3, resource: { buffer: bufs[3]! } }] });
} else {
  bg = device.createBindGroup({ layout, entries: [0, 1, 2, 3, 4].map((b) => ({ binding: b, resource: { buffer: bufs[b]! } })).concat([{ binding: 5, resource: { buffer: uni, size: 8 } } as any]) });
}
const rb = device.createBuffer({ size: 33797 * 4, usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST });
const enc = device.createCommandEncoder();
const pass = enc.beginComputePass(); pass.setPipeline(pipe);
if (auto) pass.setBindGroup(0, bg); else pass.setBindGroup(0, bg, [0]);
pass.dispatchWorkgroups(Number(process.argv[4] ?? "133")); pass.end();
enc.copyBufferToBuffer(bufs[3]!, 0, rb, 0, 33797 * 4);
device.queue.submit([enc.finish()]);
await rb.mapAsync(GPUMapMode.READ);
const r = new Uint32Array(rb.getMappedRange().slice(0));
log(`ok ${ep}: ${r[0]} ${r[1]} ${r[100]} ${r[33796]}`);
process.exit(0);
