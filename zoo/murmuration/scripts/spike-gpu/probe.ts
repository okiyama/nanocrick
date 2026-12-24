import { create, globals } from "webgpu";
Object.assign(globalThis, globals);
const gpu = create([]);
const adapter = await gpu.requestAdapter();
if (!adapter) throw new Error("no adapter");
console.log(JSON.stringify(adapter.info));
const lim: Record<string, number> = {};
for (const k of ["maxStorageBufferBindingSize", "maxBufferSize", "maxComputeWorkgroupSizeX", "maxComputeInvocationsPerWorkgroup", "maxComputeWorkgroupsPerDimension", "maxStorageBuffersPerShaderStage", "maxComputeWorkgroupStorageSize"]) lim[k] = (adapter.limits as any)[k];
console.log(JSON.stringify(lim));
console.log([...adapter.features].join(","));
const device = await adapter.requestDevice({ requiredLimits: { maxStorageBufferBindingSize: adapter.limits.maxStorageBufferBindingSize, maxBufferSize: adapter.limits.maxBufferSize, maxStorageBuffersPerShaderStage: adapter.limits.maxStorageBuffersPerShaderStage } });
const code = `
@group(0) @binding(0) var<storage, read_write> out: array<i32>;
@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) g: vec3u) {
  let i = g.x;
  if (i >= 8u) { return; }
  var a = array<i32, 8>(-7, 7, -7, 7, -2147483647 - 1, 5, -5, 0);
  var b = array<i32, 8>(2, 2, -2, -2, 3, 0, 0, 5);
  out[i * 2u] = a[i] / b[i];
  out[i * 2u + 1u] = a[i] % b[i];
}`;
const mod = device.createShaderModule({ code });
const info = await mod.getCompilationInfo();
for (const m of info.messages) console.log(m.type, m.message);
const pipe = device.createComputePipeline({ layout: "auto", compute: { module: mod, entryPoint: "main" } });
const buf = device.createBuffer({ size: 64, usage: GPUBufferUsage.STORAGE | GPUBufferUsage.COPY_SRC });
const rb = device.createBuffer({ size: 64, usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST });
const bg = device.createBindGroup({ layout: pipe.getBindGroupLayout(0), entries: [{ binding: 0, resource: { buffer: buf } }] });
const enc = device.createCommandEncoder();
const pass = enc.beginComputePass(); pass.setPipeline(pipe); pass.setBindGroup(0, bg); pass.dispatchWorkgroups(1); pass.end();
enc.copyBufferToBuffer(buf, 0, rb, 0, 64);
device.queue.submit([enc.finish()]);
await rb.mapAsync(GPUMapMode.READ);
console.log(Array.from(new Int32Array(rb.getMappedRange().slice(0))));
rb.unmap();
process.exit(0);
