// dump the default genesis table (tick 19) to a file
import { writeFileSync } from "node:fs";
import { ZooModule, RECORD_BYTES } from "../../src/sim/module";
const m = await ZooModule.create(8192);
const gen = m.gen(7n, 8192, 4096, 512, 0n, 0n, true);
for (let at = 0; at < gen.length; at += RECORD_BYTES) { m.record().set(gen.subarray(at, at + RECORD_BYTES)); m.ingest(); }
writeFileSync(process.argv[2]!, m.table());
console.log("tick", m.currentTick());
process.exit(0);
