// Build tooling: regenerate public/genesis.bin, the startup genesis stream, through the module's generator
// (`nc-zoo gen --seed 7 --slots 8192 --boids 4096 --bugs 512 --genesis-only`, byte-identical by NC-ZOO-CONF-001).
// @spec NC-ZOO-VIEW-014, NC-ZOO-CONF-001
import { writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { ZooModule } from "../src/sim/module";

const out = resolve(dirname(fileURLToPath(import.meta.url)), "../public/genesis.bin");
const module = await ZooModule.create(256);
const bytes = module.gen(7n, 8192, 4096, 512, 0n, 40n, true);
writeFileSync(out, bytes);
console.log(`gen-genesis: wrote ${bytes.length / 128} records to ${out}`);
