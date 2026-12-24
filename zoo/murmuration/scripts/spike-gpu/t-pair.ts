// run one pair (index argv[3]) of a stream through chosen steps/mask and verify keys/starts on the CPU
import { openSync, writeSync } from "node:fs";
import { readExact, readHeader } from "./common";
import { GpuTick, gpuDevice } from "./gpu-tick";
const log = (s: string) => writeSync(2, s + "\n");
await gpuDevice();
const fd = openSync(process.argv[2]!, "r");
const want = Number(process.argv[3] ?? "3");
const mask = Number(process.argv[4] ?? "31");
let input: Uint8Array | undefined, t = 0n;
for (let k = 0; ; k++) {
    const h = readHeader(fd);
    const a = readExact(fd, h.len); readExact(fd, h.len);
    if (k === want) { input = a; t = h.t; break; }
}
const g = await GpuTick.create(input!.length / 64);
g.cur = 0; g.upload(input!); g.setClock(t, mask);
await g.run(1);
log("ran tick " + t);
const keys = await g.keysSorted();
const starts = await g.startsArray();
// CPU check of the grid
const n = input!.length / 64;
const dv = new DataView(input!.buffer);
const exp: number[] = [];
const cellAxis = (p: number) => Math.min(31, Math.max(0, (p + (1 << 24)) >> 20));
const cellZ = (p: number) => Math.min(15, Math.max(0, p >> 20));
for (let i = 0; i < n; i++) {
    const o = i * 64;
    if ((dv.getUint32(o + 28, true) & 1) === 0) continue;
    const ty = dv.getUint16(o + 24, true);
    const cx = cellAxis(dv.getInt32(o, true)), cy = cellAxis(dv.getInt32(o + 4, true)), cz = cellZ(dv.getInt32(o + 40, true));
    if (ty === 0) exp.push((((cz * 32 + cy) * 32 + cx) * 65536 + i) >>> 0);
    else if (ty === 2) exp.push(((1 << 30) + ((cz * 32 + cy) * 32 + cx) * 65536 + i) >>> 0);
    else if (ty === 3) exp.push(((2 << 30) + (cy * 32 + cx) * 65536 + i) >>> 0);
    else if (ty === 1) exp.push(((3 << 30) + i) >>> 0);
}
exp.sort((a, b) => a - b);
let ok = true;
for (let i = 0; i < exp.length; i++) if (keys[i] !== exp[i]) { ok = false; log(`key ${i}: gpu ${keys[i]} cpu ${exp[i]}`); break; }
for (let i = exp.length; i < keys.length; i++) if (keys[i] !== 0xffffffff) { ok = false; log(`sentinel ${i}: ${keys[i]}`); break; }
const lb = (x: number) => { let lo = 0, hi = keys.length; while (lo < hi) { const mid = (lo + hi) >> 1; if (keys[mid]! < x) lo = mid + 1; else hi = mid; } return lo; };
for (let e = 0; e < 33797; e++) {
    let x = 0xffffffff;
    if (e < 16385) x = e * 65536; else if (e < 32770) x = (1 << 30) + (e - 16385) * 65536; else if (e < 33795) x = 2 ** 31 + (e - 32770) * 65536; else if (e === 33795) x = 3 * 2 ** 30;
    if (starts[e] !== lb(x >>> 0)) { ok = false; log(`start ${e}: gpu ${starts[e]} cpu ${lb(x >>> 0)}`); break; }
}
log(`grid ok=${ok} entries=${exp.length} preds=[${starts[33795]},${starts[33796]})`);
process.exit(0);
