// SPIKE (untracked, report only): the GPU worker of the parity spike. Reads Rust's tables from a stream file written by
// ./ref.ts, runs the WGSL tick (./tick.wgsl) on them in batches (one queue submission per batch), compares byte for
// byte and appends one JSON line per compared tick to --log. Resumable: ./drive.ts restarts it from the last
// progress line, because Dawn on llvmpipe here dies after about twenty submissions per process.
//   bun ./scripts/spike-gpu/check.ts --from s.stream --log s.jsonl --offset 0 --index 0 --batch 8 --max-batches 6
import { appendFileSync, openSync, readSync } from "node:fs";
import { aliveIn, compare, K_END, K_EXPECT, K_PAIR, K_START, merkleRoot, type Mismatch, typeOf } from "./common";
import { gpuDevice, GpuTick, type Job, MASK_ALL, MASK_BOIDS, MASK_BUGS, MASK_PREDATORS } from "./gpu-tick";

const arg = (name: string, fallback: string): string => {
    const i = process.argv.indexOf(`--${name}`);
    return i >= 0 && process.argv[i + 1] !== undefined ? process.argv[i + 1]! : fallback;
};
const FROM = arg("from", "");
const LOG = arg("log", "");
let offset = Number(arg("offset", "0"));
let index = Number(arg("index", "0"));
const BATCH = Number(arg("batch", "8"));
const MAX_BATCHES = Number(arg("max-batches", "6"));
const STAGES = arg("stages", "1,2a,2b,3").split(",");
/** alone mode resume: the offset of an EXPECT record whose table equals the GPU's table (verified), or -1 */
const RESUME = Number(arg("resume", "-1"));
const STAGE_DEF: Record<string, { mask: number; types: number[] | null }> = {
    "1": { mask: MASK_BOIDS, types: [0] },
    "2a": { mask: MASK_BUGS, types: [2] },
    "2b": { mask: MASK_PREDATORS, types: [1] },
    "3": { mask: MASK_ALL, types: null },
};

const fd = openSync(FROM, "r");
const log = (o: unknown) => appendFileSync(LOG, JSON.stringify(o) + "\n");
function readAt(pos: number, n: number): Uint8Array {
    const out = new Uint8Array(n);
    let at = 0;
    while (at < n) {
        const got = readSync(fd, out, at, n - at, pos + at);
        if (got === 0) throw new Error(`stream ended at ${pos + at}`);
        at += got;
    }
    return out;
}
function header(pos: number): { kind: number; len: number; t: bigint; next: number } {
    const h = new Uint32Array(readAt(pos, 16).buffer);
    const kind = h[0]!;
    const len = h[1]!;
    const payload = kind === K_PAIR ? 2 * len : len;
    return { kind, len, t: BigInt(h[2]!) | (BigInt(h[3]!) << 32n), next: pos + 16 + payload };
}

const { adapterInfo } = await gpuDevice();
let gpu: GpuTick | undefined;
const getGpu = async (len: number) => (gpu ??= await GpuTick.create(len / 64));
const t0 = performance.now();

for (let b = 0; b < MAX_BATCHES; b++) {
    // gather up to BATCH records of one kind
    const pairs: { pos: number; t: bigint; len: number; next: number }[] = [];
    let pos = offset;
    let ended = false;
    let startRec: { pos: number; t: bigint; len: number; next: number } | undefined;
    for (;;) {
        const h = header(pos);
        if (h.kind === K_END) {
            if (pairs.length === 0 && !startRec) {
                log({ end: JSON.parse(new TextDecoder().decode(readAt(pos + 16, h.len))), adapter: adapterInfo });
                ended = true;
            }
            break;
        }
        if (h.kind === K_START) {
            startRec = { pos, t: h.t, len: h.len, next: h.next };
            pos = h.next;
            continue;
        }
        pairs.push({ pos, t: h.t, len: h.len, next: h.next });
        pos = h.next;
        if (pairs.length >= BATCH) break;
    }
    if (ended) {
        console.log("DONE");
        process.exit(0);
    }
    const len = (startRec ?? pairs[0]!).len;
    const g = await getGpu(len);
    const kind = header(pairs[0]!.pos).kind;
    if (kind === K_PAIR) {
        const jobs: Job[] = [];
        const inputs: Uint8Array[] = [];
        const expecteds: Uint8Array[] = [];
        for (const p of pairs) {
            const input = readAt(p.pos + 16, p.len);
            inputs.push(input);
            expecteds.push(readAt(p.pos + 16 + p.len, p.len));
            for (const st of STAGES) jobs.push({ input, t: p.t, mask: STAGE_DEF[st]!.mask, ticks: 1, readOut: true });
        }
        const a = performance.now();
        const outs = await g.runBatch(jobs);
        const gpuMs = performance.now() - a;
        pairs.forEach((p, k) => {
            const input = inputs[k]!;
            const expected = expecteds[k]!;
            let catches = 0;
            let deaths = 0;
            for (let s = 0; s < p.len / 64; s++) {
                if (aliveIn(input, s) && typeOf(input, s) === 0) {
                    if ((expected[s * 64 + 28]! & 4) !== 0) catches++;
                    if (!aliveIn(expected, s)) deaths++;
                }
            }
            const stages: Record<string, unknown> = {};
            STAGES.forEach((st, si) => {
                const r = compare(outs[k * STAGES.length + si]!, expected, input, STAGE_DEF[st]!.types);
                stages[st] = r;
            });
            log({ pair: index + k, t: String(p.t), catches, deaths, stages });
        });
        index += pairs.length;
        offset = pos;
        log({ progress: { offset, index }, batch_pairs: pairs.length, batch_jobs: jobs.length, gpu_ms: Math.round(gpuMs) });
    } else if (kind === K_EXPECT) {
        // alone mode: the GPU continues from its own table; the first job of a process loads the start (or resume) table
        const jobs: Job[] = [];
        const first = !!startRec || RESUME >= 0;
        pairs.forEach((p, k) => {
            if (k === 0 && first && b === 0) {
                if (startRec) {
                    jobs.push({ input: readAt(startRec.pos + 16, startRec.len), t: startRec.t, mask: MASK_ALL, ticks: 1, readOut: true });
                } else {
                    const h = header(RESUME);
                    jobs.push({ input: readAt(RESUME + 16, h.len), t: h.t + 1n, mask: MASK_ALL, ticks: 1, readOut: true });
                }
            } else {
                jobs.push({ ticks: 1, readOut: true });
            }
        });
        const a = performance.now();
        const outs = await g.runBatch(jobs);
        const gpuMs = performance.now() - a;
        let lastGood = -1;
        let mismatch = false;
        pairs.forEach((p, k) => {
            const expected = readAt(p.pos + 16, p.len);
            const r = compare(outs[k]!, expected, expected, null);
            const line: Record<string, unknown> = { alone: index + k, t: String(p.t), bad: r.bad, first: r.first ?? null };
            if (k === pairs.length - 1 || r.bad > 0) {
                line.gpu_root = merkleRoot(outs[k]!);
                line.rust_root = merkleRoot(expected);
            }
            log(line);
            if (r.bad === 0 && !mismatch) lastGood = k;
            else mismatch = true;
        });
        index += pairs.length;
        offset = pos;
        log({ progress: { offset, index, resume: lastGood >= 0 && !mismatch ? pairs[lastGood]!.pos : -1, mismatch }, batch_ticks: pairs.length, gpu_ms: Math.round(gpuMs) });
        if (mismatch) {
            console.log("MISMATCH");
            process.exit(0);
        }
    } else {
        throw new Error(`unexpected record kind ${kind}`);
    }
    console.error(`batch ${b}: index ${index}, ${((performance.now() - t0) / 1000).toFixed(0)} s`);
}
console.log("MORE");
process.exit(0);
