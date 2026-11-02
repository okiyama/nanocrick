import { expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { RECORD_BYTES, Ingest, ZooModule } from "../src/sim/module";
import { sha256Hex } from "./helpers";

const FIXTURE = `${import.meta.dir}/../../sim/fixtures/z1.json`;

/** Z1: seed 0x4E43_5A4F_4F31, slot_count 4096, boids 2048, ticks 400, checkpoint_every 40. */
const Z1 = { seed: 0x4e435a4f4f31n, slots: 4096, boids: 2048, bugs: 256, ticks: 400n, every: 40n } as const;

// @spec NC-ZOO-CONF-003, NC-ZOO-SP-005
test("Z1 through the wasm module reproduces the committed image and dlq digests of z1.json", async () => {
    if (!existsSync(FIXTURE))
        throw new Error(`golden fixture ${FIXTURE} does not exist: generate it with the native nc-zoo (NC-ZOO-CONF-002)`);
    const fixture = JSON.parse(readFileSync(FIXTURE, "utf8")) as { export_sha256: string; dlq_sha256: string };
    expect(fixture.export_sha256).toMatch(/^[0-9a-f]{64}$/);
    expect(fixture.dlq_sha256).toMatch(/^[0-9a-f]{64}$/);

    const mod = await ZooModule.create(Z1.slots);
    try {
        const stream = mod.gen(Z1.seed, Z1.slots, Z1.boids, Z1.bugs, Z1.ticks, Z1.every, false);
        expect(stream.length % RECORD_BYTES).toBe(0);
        const records = stream.length / RECORD_BYTES;
        let last = -1;
        for (let i = 0; i < records; i++) {
            const view = new Uint8Array(mod.exports.memory.buffer, mod.recordPtr(), RECORD_BYTES);
            view.set(stream.subarray(i * RECORD_BYTES, (i + 1) * RECORD_BYTES));
            last = mod.ingest();
        }
        expect(last).toBe(Ingest.EndOfStream);
        expect(sha256Hex(mod.image())).toBe(fixture.export_sha256);
        expect(Buffer.from(mod.dlqDigest()).toString("hex")).toBe(fixture.dlq_sha256);
        // the digest the module keeps equals a SHA-256 of the DLQ-form records it holds when the DLQ never wrapped
        expect(mod.dlqCount()).toBeGreaterThan(0n);
    } finally {
        mod.destroy();
    }
});
