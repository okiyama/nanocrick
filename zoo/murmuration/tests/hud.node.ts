import { expect, setDefaultTimeout, test } from "bun:test";
import { pressKey, releaseKey } from "@dylanebert/shallot/input";
import { TIMEOUT } from "@dylanebert/shallot/testing";
import { FileIo } from "../src/plugin/files";
import { HudView, hudState } from "../src/plugin/hud";
import { withExhibit } from "./exhibit";

setDefaultTimeout(TIMEOUT.node);

const hex = (b: Uint8Array) => Buffer.from(b).toString("hex");

// @spec NC-ZOO-VIEW-010
test("the HUD state mirrors the module: tick, epoch, alive counts per type (boids, predators, trees), state_root, DLQ, window, audio drops, frame time", async () => {
    await withExhibit(({ world, module, ticks }) => {
        const base = module().currentTick(); // the batched genesis ends with TICK 23 (NC-ZOO-VIEW-014, NC-ZOO-CONF-001)
        ticks(9);
        world.step(0);
        const m = module();
        const h = hudState(world);
        expect(h.tick).toBe(base + 3n);
        expect(h.epoch).toBe(0n);
        expect(h.alive).toEqual([m.alive(0), m.alive(1), m.alive(3)]); // boids, predators, trees
        expect(h.alive[2]).toBeGreaterThan(0);
        expect(h.alive[0]).toBeGreaterThan(0);
        expect(h.logBase).toBe(0);
        expect(h.stateRoot).toMatch(/^[0-9a-f]{64}$/);
        expect(h.stateRoot).toBe(hex(m.stateRoot()));
        expect(h.dlqCount).toBe(m.dlqCount());
        expect([h.windowLow, h.windowHigh]).toEqual([m.windowLow(), m.currentTick()]);
        expect(h.audioDropped).toBe(m.audioDropped());
        expect(Number.isFinite(h.frameMs)).toBe(true);
    });
});

// @spec NC-ZOO-VIEW-010
test("the state_root is recomputed after every sim tick", async () => {
    await withExhibit(({ world, module, ticks }) => {
        ticks(3);
        const a = hudState(world).stateRoot;
        ticks(3);
        const b = hudState(world).stateRoot;
        expect(a).not.toBe(b);
        expect(b).toBe(hex(module().stateRoot()));
    });
});

// @spec NC-ZOO-VIEW-010
test("the HUD shows the epoch after a barrier and the last DLQ reason name after a poison record", async () => {
    await withExhibit(({ world, ticks }) => {
        ticks(123);
        world.step(0);
        expect(hudState(world).epoch).toBe(1n);
        const dlq = hudState(world).dlqCount;
        pressKey(world, "KeyV");
        world.step(0);
        releaseKey(world, "KeyV");
        const h = hudState(world);
        expect(h.dlqCount).toBe(dlq + 1n);
        expect(h.lastDlqReasonName).toBe("POISON_MARKED");
    });
});

const PALETTE_NAMES = ["sunset", "aurora", "flamingo", "ocean", "citrus", "candy", "meadow", "twilight"];

// @spec NC-ZOO-VIEW-010
test("the HUD shows the current palette's name: sunset at presentation time 0, aurora after the first advance has finished its crossfade", async () => {
    await withExhibit(({ world }) => {
        world.step(0);
        expect(hudState(world).palette).toBe("sunset");
        world.setTimeScale(1000); // one clamped frame step of 4/60 s advances presentation time by 66.7 s
        world.step(1 / 15);
        expect(world.time.elapsed).toBeGreaterThan(57); // past 45 s + the 12 s crossfade, before 90 s
        expect(world.time.elapsed).toBeLessThan(90);
        const name = hudState(world).palette;
        expect(PALETTE_NAMES).toContain(name);
        expect(name).toBe("aurora");
    });
});

/** Install a render spy on the HUD overlay and return the states it was given. */
function spyHud(world: Parameters<typeof hudState>[0]) {
    const shown: unknown[] = [];
    world.resource(HudView).render = (state) => void shown.push(state);
    return shown;
}

function press(world: Parameters<typeof hudState>[0], key: string) {
    pressKey(world, key);
    world.step(0);
    releaseKey(world, key);
}

// @spec NC-ZOO-VIEW-010
test("the HUD is hidden when the page loads and the Hud system writes nothing while it is hidden", async () => {
    await withExhibit(({ world, ticks }) => {
        const shown = spyHud(world);
        expect(world.resource(HudView).visible).toBe(false);
        ticks(3);
        world.step(0);
        world.step(0.016);
        expect(shown.length).toBe(0);
    });
});

// @spec NC-ZOO-VIEW-010
test("each press of KeyH shows or hides the HUD; while shown the Hud system writes every frame, once hidden again it writes nothing", async () => {
    await withExhibit(({ world }) => {
        const shown = spyHud(world);
        press(world, "KeyH");
        expect(world.resource(HudView).visible).toBe(true);
        expect(shown.length).toBe(1);
        world.step(0);
        expect(shown.length).toBe(2);
        press(world, "KeyH");
        expect(world.resource(HudView).visible).toBe(false);
        const after = shown.length;
        world.step(0);
        world.step(0);
        expect(shown.length).toBe(after);
        press(world, "KeyH");
        expect(world.resource(HudView).visible).toBe(true);
        expect(shown.length).toBeGreaterThan(after);
    });
});

// @spec NC-ZOO-VIEW-010
test("KeyH is not a command: pressing it ingests no record", async () => {
    await withExhibit(({ world, host }) => {
        const before = host.ingressLog.length;
        press(world, "KeyH");
        expect(host.ingressLog.length).toBe(before);
    });
});

// @spec NC-ZOO-VIEW-010
test("while hidden the HUD computes nothing: no Merkle root is requested however many sim ticks pass, and one is once it is shown", async () => {
    await withExhibit((x) => {
        const { world, host, ticks } = x;
        const real = x.module();
        let roots = 0;
        host.module = Object.create(real, { stateRoot: { value: () => (roots++, real.stateRoot()) } });
        spyHud(world);
        for (let i = 0; i < 4; i++) {
            ticks(3);
            world.step(0.016);
        }
        expect(roots).toBe(0);
        press(world, "KeyH");
        expect(roots).toBeGreaterThan(0);
        host.module = real;
    });
});

// @spec NC-ZOO-VIEW-010
test("any other key of the control table pressed while the HUD is hidden shows it; KeyH hides it again", async () => {
    for (const key of ["Space", "KeyP", "KeyE", "KeyX", "KeyV", "KeyT", "ArrowLeft", "ArrowRight", "Enter", "Escape", "KeyS", "KeyL", "KeyI", "KeyK"]) {
        await withExhibit(({ world }) => {
            const io = world.resource(FileIo); // the file seam: no DOM in a headless run
            io.save = () => {};
            io.pick = async () => undefined;
            expect(world.resource(HudView).visible, key).toBe(false);
            press(world, key);
            expect(world.resource(HudView).visible, key).toBe(true);
            press(world, key); // already shown: it stays shown
            expect(world.resource(HudView).visible, key).toBe(true);
            press(world, "KeyH");
            expect(world.resource(HudView).visible, key).toBe(false);
        });
    }
});

// @spec NC-ZOO-VIEW-010
test("a key outside the control table (KeyB, KeyQ) does not show the HUD", async () => {
    await withExhibit(({ world }) => {
        press(world, "KeyB");
        press(world, "KeyQ");
        expect(world.resource(HudView).visible).toBe(false);
    });
});
