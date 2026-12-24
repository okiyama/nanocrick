// SPIKE (untracked, report only): host side of the WGSL tick in ./tick.wgsl over the `webgpu` package (Dawn).
// Two table buffers ping-pong; per tick: prologue, keys, bitonic stages, starts, steer, catches, advance.
// Nothing here computes a state value: the host only uploads, dispatches and reads back.
//
// Dawn 0.6.2 on Mesa llvmpipe in this WSL2 box crashes or hangs the process (bun and node alike) after about twenty
// queue submissions, and whenever its async completion path is polled while work is still pending. So the host
// batches whole experiments into ONE submission (inputs staged through a mappedAtCreation buffer, outputs copied into
// one MAP_READ buffer), blocks until llvmpipe's CPU threads go idle, and only then maps; a driver restarts the worker
// process between batches (see ./check.ts and ./drive.ts).
import { readFileSync } from "node:fs";
import { create, globals } from "webgpu";

Object.assign(globalThis, globals);

const SIN_TABLE = Int32Array.from(JSON.parse(readFileSync(new URL("./sin.json", import.meta.url).pathname, "utf8")) as number[]);

export const MASK_BOIDS = 1;
export const MASK_PREDATORS = 2;
export const MASK_BUGS = 4;
export const MASK_TREES = 8;
export const MASK_CATCH = 16;
export const MASK_ALL = 31;

export const STARTS_LEN = 33797;
const CLOCK_WORDS = 20;

/** Every Dawn wrapper is kept reachable so no finalizer releases a Dawn object during the run. */
export const keepAlive: unknown[] = [];

/** Block until this process's CPU time stops advancing (llvmpipe idle): 25 ms windows with under 2 ms of CPU. */
export function waitIdle(): void {
    for (;;) {
        const a = process.cpuUsage();
        Bun.sleepSync(25);
        const d = process.cpuUsage(a);
        if (d.user + d.system < 2000) return;
    }
}

let devicePromise: Promise<{ device: GPUDevice; adapterInfo: string }> | undefined;

export function gpuDevice(): Promise<{ device: GPUDevice; adapterInfo: string }> {
    devicePromise ??= (async () => {
        const gpu = create([]);
        const adapter = await gpu.requestAdapter();
        if (!adapter) throw new Error("no WebGPU adapter");
        const i = adapter.info;
        const adapterInfo = [i.vendor, i.architecture, i.device, i.description].filter((s) => s).join(" | ");
        const device = await adapter.requestDevice({
            requiredLimits: { maxStorageBufferBindingSize: adapter.limits.maxStorageBufferBindingSize, maxBufferSize: adapter.limits.maxBufferSize },
        });
        return { device, adapterInfo };
    })();
    return devicePromise;
}

/** One unit of a batch: optionally load a table and/or set the clock, run `ticks` ticks, optionally read the table. */
export interface Job {
    input?: Uint8Array;
    t?: bigint;
    mask?: number;
    ticks: number;
    readOut: boolean;
}

export class GpuTick {
    readonly slotCount: number;
    readonly n2: number;
    readonly tableBytes: number;
    readonly stages: [number, number][];
    private readonly device: GPUDevice;
    private readonly tables: GPUBuffer[];
    private readonly keys: GPUBuffer;
    private readonly starts: GPUBuffer;
    private readonly clock: GPUBuffer;
    private readonly sortParams: GPUBuffer;
    private readonly sin: GPUBuffer;
    private readonly bindGroups: GPUBindGroup[];
    private readonly pipes: Record<string, GPUComputePipeline>;
    /** index of the buffer holding the current table */
    private cur = 0;

    private constructor(device: GPUDevice, slotCount: number, pipes: Record<string, GPUComputePipeline>, layout: GPUBindGroupLayout) {
        this.device = device;
        this.slotCount = slotCount;
        let n2 = 1;
        while (n2 < slotCount) n2 <<= 1;
        n2 = Math.max(n2, 512);
        this.n2 = n2;
        this.tableBytes = slotCount * 64;
        this.pipes = pipes;
        const storage = GPUBufferUsage.STORAGE | GPUBufferUsage.COPY_SRC | GPUBufferUsage.COPY_DST;
        this.tables = [0, 1].map(() => device.createBuffer({ size: this.tableBytes, usage: storage }));
        this.keys = device.createBuffer({ size: n2 * 4, usage: storage });
        this.starts = device.createBuffer({ size: STARTS_LEN * 4, usage: storage });
        this.clock = device.createBuffer({ size: CLOCK_WORDS * 4, usage: storage });
        this.stages = [];
        for (let k = 2; k <= n2; k <<= 1) for (let j = k >> 1; j > 0; j >>= 1) this.stages.push([k, j]);
        this.sortParams = device.createBuffer({ size: this.stages.length * 256, usage: GPUBufferUsage.UNIFORM, mappedAtCreation: true });
        const sp = new Uint32Array(this.sortParams.getMappedRange());
        this.stages.forEach(([k, j], s) => {
            sp[s * 64] = k;
            sp[s * 64 + 1] = j;
        });
        this.sortParams.unmap();
        this.sin = device.createBuffer({ size: 1024, usage: GPUBufferUsage.STORAGE, mappedAtCreation: true });
        new Int32Array(this.sin.getMappedRange()).set(SIN_TABLE);
        this.sin.unmap();
        this.bindGroups = [0, 1].map((s) =>
            device.createBindGroup({
                layout,
                entries: [
                    { binding: 0, resource: { buffer: this.tables[s]! } },
                    { binding: 1, resource: { buffer: this.tables[1 - s]! } },
                    { binding: 2, resource: { buffer: this.keys } },
                    { binding: 3, resource: { buffer: this.starts } },
                    { binding: 4, resource: { buffer: this.clock } },
                    { binding: 5, resource: { buffer: this.sortParams, size: 8 } },
                    { binding: 6, resource: { buffer: this.sin } },
                ],
            }),
        );
    }

    static async create(slotCount: number, wgslPath = process.env.SPIKE_WGSL ?? new URL("./tick.wgsl", import.meta.url).pathname): Promise<GpuTick> {
        const { device } = await gpuDevice();
        const code = readFileSync(wgslPath, "utf8");
        const module = device.createShaderModule({ code });
        const info = await module.getCompilationInfo();
        const errors = info.messages.filter((m) => m.type === "error");
        for (const m of info.messages) console.error(`wgsl ${m.type} ${m.lineNum}:${m.linePos} ${m.message}`);
        if (errors.length) throw new Error("WGSL compilation failed");
        const ro = { type: "read-only-storage" as const };
        const rw = { type: "storage" as const };
        const layout = device.createBindGroupLayout({
            entries: [
                { binding: 0, visibility: GPUShaderStage.COMPUTE, buffer: ro },
                { binding: 1, visibility: GPUShaderStage.COMPUTE, buffer: rw },
                { binding: 2, visibility: GPUShaderStage.COMPUTE, buffer: rw },
                { binding: 3, visibility: GPUShaderStage.COMPUTE, buffer: rw },
                { binding: 4, visibility: GPUShaderStage.COMPUTE, buffer: rw },
                { binding: 5, visibility: GPUShaderStage.COMPUTE, buffer: { type: "uniform", hasDynamicOffset: true, minBindingSize: 8 } },
                { binding: 6, visibility: GPUShaderStage.COMPUTE, buffer: ro },
            ],
        });
        const pipelineLayout = device.createPipelineLayout({ bindGroupLayouts: [layout] });
        const pipes: Record<string, GPUComputePipeline> = {};
        for (const entryPoint of ["prologue", "advance", "build_keys", "bitonic", "build_starts", "steer", "catches"]) {
            pipes[entryPoint] = device.createComputePipeline({ layout: pipelineLayout, compute: { module, entryPoint } });
        }
        return new GpuTick(device, slotCount, pipes, layout);
    }

    /** The dispatch shape of one tick. */
    dispatchShape() {
        const wg = (n: number, size: number) => Math.ceil(n / size);
        const perStep: Record<string, { dispatches: number; workgroups: number; wgSize: number }> = {
            prologue: { dispatches: 1, workgroups: 1, wgSize: 1 },
            build_keys: { dispatches: 1, workgroups: wg(this.n2, 256), wgSize: 256 },
            bitonic: { dispatches: this.stages.length, workgroups: this.stages.length * wg(this.n2 / 2, 256), wgSize: 256 },
            build_starts: { dispatches: 1, workgroups: wg(STARTS_LEN, 256), wgSize: 256 },
            steer: { dispatches: 1, workgroups: wg(this.slotCount, 64), wgSize: 64 },
            catches: { dispatches: 1, workgroups: wg(this.slotCount, 64), wgSize: 64 },
            advance: { dispatches: 1, workgroups: 1, wgSize: 1 },
        };
        let dispatches = 0;
        let workgroups = 0;
        let threads = 0;
        for (const s of Object.values(perStep)) {
            dispatches += s.dispatches;
            workgroups += s.workgroups;
            threads += s.workgroups * s.wgSize;
        }
        return { passes: 7, dispatches, workgroups, threads, perStep };
    }

    /** Encode `ticks` whole ticks; one compute pass per step (the bitonic stages share one pass). */
    private encodeTicks(enc: GPUCommandEncoder, ticks: number): void {
        const steps = (process.env.SPIKE_STEPS ?? "prologue,keys,sort,starts,steer,catches,advance").split(",");
        const wg = (n: number, size: number) => Math.ceil(n / size);
        for (let k = 0; k < ticks; k++) {
            const bg = this.bindGroups[this.cur]!;
            for (const step of steps) {
                const pass = enc.beginComputePass();
                keepAlive.push(pass);
                pass.setBindGroup(0, bg, [0]);
                if (step === "prologue") {
                    pass.setPipeline(this.pipes.prologue!);
                    pass.dispatchWorkgroups(1);
                } else if (step === "keys") {
                    pass.setPipeline(this.pipes.build_keys!);
                    pass.dispatchWorkgroups(wg(this.n2, 256));
                } else if (step === "sort") {
                    pass.setPipeline(this.pipes.bitonic!);
                    for (let s = 0; s < this.stages.length; s++) {
                        pass.setBindGroup(0, bg, [s * 256]);
                        pass.dispatchWorkgroups(wg(this.n2 / 2, 256));
                    }
                } else if (step === "starts") {
                    pass.setPipeline(this.pipes.build_starts!);
                    pass.dispatchWorkgroups(wg(STARTS_LEN, 256));
                } else if (step === "steer") {
                    pass.setPipeline(this.pipes.steer!);
                    pass.dispatchWorkgroups(wg(this.slotCount, 64));
                } else if (step === "catches") {
                    pass.setPipeline(this.pipes.catches!);
                    pass.dispatchWorkgroups(wg(this.slotCount, 64));
                } else if (step === "advance") {
                    pass.setPipeline(this.pipes.advance!);
                    pass.dispatchWorkgroups(1);
                }
                pass.end();
            }
            this.cur = 1 - this.cur;
        }
    }

    /**
     * Run a batch of jobs in ONE submission and return the tables of the jobs with `readOut`, in order. A job with
     * `input` loads it into the current buffer; a job with `t` sets the clock (t, mask); a job without either
     * continues from the previous job's table and clock (the clock advances on the GPU).
     */
    async runBatch(jobs: Job[]): Promise<Uint8Array[]> {
        const align = (n: number) => Math.ceil(n / 256) * 256;
        let stagingSize = 0;
        const clockOff: number[] = [];
        const inputOff: number[] = [];
        for (const j of jobs) {
            clockOff.push(j.t !== undefined ? stagingSize : -1);
            if (j.t !== undefined) stagingSize += 256;
            inputOff.push(j.input ? stagingSize : -1);
            if (j.input) stagingSize += align(this.tableBytes);
        }
        const staging = this.device.createBuffer({ size: Math.max(stagingSize, 256), usage: GPUBufferUsage.COPY_SRC, mappedAtCreation: true });
        const sm = new Uint8Array(staging.getMappedRange());
        jobs.forEach((j, k) => {
            if (j.t !== undefined) {
                const c = new Uint32Array(8);
                c[0] = Number(j.t & 0xffffffffn);
                c[1] = Number(j.t >> 32n);
                c[2] = j.mask ?? MASK_ALL;
                c[3] = this.slotCount;
                c[4] = this.n2;
                sm.set(new Uint8Array(c.buffer), clockOff[k]!);
            }
            if (j.input) {
                if (j.input.byteLength !== this.tableBytes) throw new Error(`table is ${j.input.byteLength} bytes, expected ${this.tableBytes}`);
                sm.set(j.input, inputOff[k]!);
            }
        });
        staging.unmap();
        const reads = jobs.filter((j) => j.readOut).length;
        const readback = this.device.createBuffer({ size: Math.max(reads * this.tableBytes, 256), usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST });
        const enc = this.device.createCommandEncoder();
        let r = 0;
        jobs.forEach((j, k) => {
            if (j.input) {
                this.cur = 0;
                enc.copyBufferToBuffer(staging, inputOff[k]!, this.tables[0]!, 0, this.tableBytes);
            }
            if (j.t !== undefined) enc.copyBufferToBuffer(staging, clockOff[k]!, this.clock, 0, 32);
            this.encodeTicks(enc, j.ticks);
            if (j.readOut) enc.copyBufferToBuffer(this.tables[this.cur]!, 0, readback, r++ * this.tableBytes, this.tableBytes);
        });
        const cb = enc.finish();
        keepAlive.push(staging, readback, enc, cb);
        this.device.queue.submit([cb]);
        waitIdle();
        await readback.mapAsync(GPUMapMode.READ);
        const all = new Uint8Array(readback.getMappedRange().slice(0));
        readback.unmap();
        const out: Uint8Array[] = [];
        for (let k = 0; k < reads; k++) out.push(all.subarray(k * this.tableBytes, (k + 1) * this.tableBytes));
        return out;
    }
}
