import { expect, setDefaultTimeout, test } from "bun:test";
import { pressKey, releaseKey } from "@dylanebert/shallot/input";
import { TIMEOUT } from "@dylanebert/shallot/testing";
import { FileIo } from "../src/plugin/files";
import { hudState } from "../src/plugin/hud";
import { ZooModule } from "../src/sim/module";
import { type Exhibit, withExhibit } from "./exhibit";
import { imageHeader } from "./records";

setDefaultTimeout(TIMEOUT.node);

function tap(x: Exhibit, key: string) {
    pressKey(x.world, key);
    x.world.step(0);
    releaseKey(x.world, key);
}

/** Replace the file seam with a recorder; `choose` is what the picker returns. */
function fileSeam(x: Exhibit, choose?: Uint8Array) {
    const saved: { name: string; bytes: Uint8Array }[] = [];
    const io = x.world.resource(FileIo);
    io.save = (name, bytes) => saved.push({ name, bytes: bytes.slice() });
    io.pick = async () => choose;
    return saved;
}

// 123 fixed ticks = TICK 0..39, CHECKPOINT 1, TICK 40
const TO_EPOCH_1 = 123;

// @spec NC-ZOO-VIEW-012
test("KeyS downloads the committed image as murmuration-epoch-E.bin; KeyI downloads the ingress log", async () => {
    await withExhibit((x) => {
        const saved = fileSeam(x);
        x.ticks(TO_EPOCH_1);
        x.world.step(0);
        tap(x, "KeyS");
        expect(saved.map((s) => s.name)).toEqual(["murmuration-epoch-1.bin"]);
        expect(saved[0]!.bytes).toEqual(new Uint8Array(x.module().image()));
        tap(x, "KeyI");
        expect(saved[1]!.name).toBe("murmuration-ingress.bin");
        expect(saved[1]!.bytes).toEqual(x.server.ingressLog.bytes());
    });
});

// @spec NC-ZOO-VIEW-012
test("KeyL with a valid image restores through nz_restore, truncates a long-enough log to ingress_record_offset and refreshes the committed image", async () => {
    await withExhibit(async (x) => {
        const saved = fileSeam(x);
        x.ticks(TO_EPOCH_1);
        x.world.step(0);
        const image1 = new Uint8Array(x.module().image());
        const { ingressRecordOffset, epochId } = imageHeader(image1);
        expect(epochId).toBe(1n);
        x.ticks(120); // epoch 2 and a longer log
        x.world.step(0);
        expect(x.server.ingressLog.length).toBeGreaterThan(ingressRecordOffset);

        x.world.resource(FileIo).pick = async () => image1;
        tap(x, "KeyL");
        await Promise.resolve();
        x.world.step(0);
        expect(x.module().epoch()).toBe(1n);
        expect(x.server.ingressLog.length).toBe(ingressRecordOffset);
        tap(x, "KeyS");
        expect(saved.at(-1)!.name).toBe("murmuration-epoch-1.bin");
        expect(saved.at(-1)!.bytes).toEqual(image1);
        expect(hudState(x.world).verifyLine).toMatch(/restored epoch 1/);
    });
});

// @spec NC-ZOO-VIEW-012
test("KeyL with an image whose ingress_record_offset exceeds the log clears the log", async () => {
    await withExhibit(async (x) => {
        // an image from "another session": generated and committed by a separate instance of the same slot_count
        const other = await ZooModule.create(x.module().slotCount);
        let foreign: Uint8Array;
        try {
            // a flock that fills the capacity (64 static slots, the boids, the harrier), many records before the first barrier
            const stream = other.gen(7n, other.slotCount, other.slotCount - 65, 0, 50n, 40n, false);
            for (let i = 0; i < stream.length / 128; i++) {
                new Uint8Array(other.exports.memory.buffer, other.recordPtr(), 128).set(stream.subarray(i * 128, (i + 1) * 128));
                other.ingest();
            }
            foreign = new Uint8Array(other.image());
        } finally {
            other.destroy();
        }
        const offset = imageHeader(foreign).ingressRecordOffset;
        x.ticks(6);
        x.world.step(0);
        expect(x.server.ingressLog.length).toBeLessThan(offset);

        fileSeam(x, foreign);
        tap(x, "KeyL");
        await Promise.resolve();
        x.world.step(0);
        expect(x.server.ingressLog.length).toBe(0);
        expect(x.module().epoch()).toBe(imageHeader(foreign).epochId);
    });
});

// @spec NC-ZOO-VIEW-012
test("KeyL with a file nz_restore refuses leaves the module, the log and the committed image unchanged and says so on the HUD", async () => {
    await withExhibit(async (x) => {
        x.ticks(TO_EPOCH_1);
        x.world.step(0);
        const root = new Uint8Array(x.module().stateRoot());
        const image = new Uint8Array(x.module().image());
        const logLength = x.server.ingressLog.length;

        fileSeam(x, new Uint8Array(8192).fill(0xab));
        tap(x, "KeyL");
        await Promise.resolve();
        x.world.step(0);
        expect(new Uint8Array(x.module().stateRoot())).toEqual(root);
        expect(new Uint8Array(x.module().image())).toEqual(image);
        expect(x.server.ingressLog.length).toBe(logLength);
        expect(hudState(x.world).verifyLine).not.toMatch(/^restored/);
        expect(hudState(x.world).verifyLine.length).toBeGreaterThan(0);
    });
});

// @spec NC-ZOO-VIEW-013
test("KeyK rebuilds the module from the committed image plus the log tail and reports a matching state_root", async () => {
    await withExhibit((x) => {
        fileSeam(x);
        const base = x.module().currentTick(); // the batched genesis ends with TICK G - 1 (NC-ZOO-VIEW-014, NC-ZOO-CONF-001)
        x.ticks(TO_EPOCH_1 + 30); // epoch 1 committed, then ten more sim ticks
        x.world.step(0);
        const old = x.module();
        const root = Buffer.from(old.stateRoot()).toString("hex");
        const logBytes = new Uint8Array(x.server.ingressLog.bytes());

        tap(x, "KeyK");
        const fresh = x.module();
        expect(fresh).not.toBe(old);
        expect(fresh.slotCount).toBe(old.slotCount);
        expect(Buffer.from(fresh.stateRoot()).toString("hex")).toBe(root);
        expect(fresh.currentTick()).toBe(base + 51n);
        expect(hudState(x.world).verifyLine).toMatch(/state_root matches/);
        expect(x.server.ingressLog.bytes()).toEqual(logBytes); // the drill re-ingests; it does not re-log
    });
});

// @spec NC-ZOO-VIEW-013
test("KeyK before any barrier re-ingests the whole log into a fresh instance", async () => {
    await withExhibit((x) => {
        fileSeam(x);
        x.ticks(30);
        x.world.step(0);
        const old = x.module();
        expect(old.imageLen()).toBe(0);
        const root = Buffer.from(old.stateRoot()).toString("hex");
        tap(x, "KeyK");
        expect(x.module()).not.toBe(old);
        expect(Buffer.from(x.module().stateRoot()).toString("hex")).toBe(root);
        expect(hudState(x.world).verifyLine).toMatch(/state_root matches/);
    });
});

// @spec NC-ZOO-VIEW-022, NC-ZOO-VIEW-003, NC-ZOO-VIEW-013
test("a barrier while the log holds more than the cap trims it to the image's ingress_record_offset; the download is named from the base and the restore drill still matches", async () => {
    await withExhibit((x) => {
        const saved = fileSeam(x);
        const log = x.server.ingressLog;
        log.cap = 10; // the constant is 2^20; a headless run cannot fill that
        expect(log.base).toBe(0);
        const before = log.end;
        x.ticks(TO_EPOCH_1);
        x.world.step(0);
        const { ingressRecordOffset } = imageHeader(new Uint8Array(x.module().image()));
        expect(ingressRecordOffset).toBeGreaterThan(10);
        expect(log.base).toBe(ingressRecordOffset);
        expect(log.end).toBe(before + 41 + 1); // 41 TICKs and one CHECKPOINT: the stream index keeps counting after the trim
        expect(log.length).toBe(log.end - log.base);
        tap(x, "KeyI");
        expect(saved[0]!.name).toBe(`murmuration-ingress-from-${ingressRecordOffset}.bin`);
        expect(saved[0]!.bytes.length).toBe(log.length * 128);
        const drill = x.server.restoreDrill();
        expect(drill.match).toBe(true);
        expect(drill.replayed).toBe(log.end - ingressRecordOffset);
    });
});
