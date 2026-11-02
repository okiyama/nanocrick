import { expect, setDefaultTimeout, test } from "bun:test";
import { pressKey, releaseKey } from "@dylanebert/shallot/input";
import { TIMEOUT } from "@dylanebert/shallot/testing";
import { FileIo } from "../src/plugin/files";
import { HudView, hudState } from "../src/plugin/hud";
import { withExhibit } from "./exhibit";
import { jumpTo } from "./frames";

setDefaultTimeout(TIMEOUT.node);

const hex = (b: Uint8Array) => Buffer.from(b).toString("hex");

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
test("the HUD state mirrors the server: tick, epoch, alive counts per type (boids, predators, bugs, trees), state_root, DLQ, window, audio drops, log base, slot_count and the server's tick time", async () => {
    await withExhibit(({ world, host, module, ticks }) => {
        press(world, "KeyH"); // shown: the server then reports the state_root with every reply
        const base = module().currentTick(); // the batched genesis ends with TICK G - 1 (NC-ZOO-VIEW-014, NC-ZOO-CONF-001)
        ticks(9);
        world.step(0);
        const m = module();
        const h = hudState(world);
        expect(h.tick).toBe(base + 3n);
        expect(h.epoch).toBe(0n);
        expect(h.alive).toEqual([m.alive(0), m.alive(1), m.alive(2), m.alive(3)]); // boids, predators, bugs, trees
        expect(h.alive[3]).toBeGreaterThan(0);
        expect(h.alive[0]).toBeGreaterThan(0);
        expect(h.logBase).toBe(0);
        expect(h.stateRoot).toMatch(/^[0-9a-f]{64}$/);
        expect(h.stateRoot).toBe(hex(m.stateRoot()));
        expect(h.dlqCount).toBe(m.dlqCount());
        expect([h.windowLow, h.windowHigh]).toEqual([m.windowLow(), m.currentTick()]);
        expect(h.audioDropped).toBe(m.audioDropped());
        expect(h.slotCount).toBe(m.slotCount);
        expect(h.tickMs).toBe(host.tickMs);
        expect(Number.isFinite(h.tickMs)).toBe(true);
        expect(h.tickMs).toBeGreaterThanOrEqual(0);
        expect(h.frame.band).toMatch(/^(target|good|fine|poor)$/);
    });
});

// @spec NC-ZOO-VIEW-010
test("the HUD state carries the alive counts per bird species beside the counts per type, and the name of the flock the camera follows", async () => {
    await withExhibit((x) => {
        const { world, module, ticks } = x;
        ticks(3);
        world.step(0);
        const m = module();
        const h = hudState(world);
        expect([...h.species]).toEqual([0, 1, 2, 3].map((s) => m.flockStats(s).n));
        expect(h.species.reduce((a, b) => a + b, 0)).toBe(h.alive[0]); // the species partition the boids
        expect(h.species.every((n) => n > 0)).toBe(true);
        expect(h.following).toBe("all birds"); // the first segment of the interest schedule
        jumpTo(x, 80);
        expect(hudState(world).following).toBe("starlings");
        jumpTo(x, 230);
        expect(hudState(world).following).toBe("swifts");
        expect([...hudState(world).species]).toEqual([0, 1, 2, 3].map((s) => m.flockStats(s).n));
    });
});

// @spec NC-ZOO-VIEW-010
test("the state_root is recomputed after every sim tick", async () => {
    await withExhibit(({ world, module, ticks }) => {
        press(world, "KeyH");
        ticks(3);
        const a = hudState(world).stateRoot;
        expect(a).toMatch(/^[0-9a-f]{64}$/);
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
    await withExhibit(({ world, server }) => {
        const before = server.ingressLog.length;
        press(world, "KeyH");
        expect(server.ingressLog.length).toBe(before);
    });
});

// @spec NC-ZOO-VIEW-010
test("while hidden the HUD computes nothing: the server computes no Merkle root however many sim ticks pass, and one after every sim tick once the HUD is shown", async () => {
    await withExhibit((x) => {
        const { world, server, ticks } = x;
        const real = x.module();
        let roots = 0;
        server.module = Object.create(real, { stateRoot: { value: () => (roots++, real.stateRoot()) } });
        spyHud(world);
        for (let i = 0; i < 4; i++) {
            ticks(3);
            world.step(0.016);
        }
        expect(roots).toBe(0);
        expect(hudState(world).stateRoot).toBe("");
        press(world, "KeyH");
        expect(roots).toBe(0); // the request carries no reply of its own: the root rides the next table
        ticks(3);
        expect(roots).toBe(1);
        ticks(6);
        expect(roots).toBe(3);
        expect(hudState(world).stateRoot).toBe(hex(real.stateRoot()));
        press(world, "KeyH"); // hidden again
        const after = roots;
        ticks(6);
        expect(roots).toBe(after);
        server.module = real;
    });
});

// @spec NC-ZOO-VIEW-010
test("KeyH tells the server whether the HUD is shown; any other key of the control table that shows it does too", async () => {
    await withExhibit((x) => {
        const { world, server, host } = x;
        expect(server.hudShown).toBe(false);
        expect(host.hudShown).toBe(false);
        press(world, "KeyH");
        expect([host.hudShown, server.hudShown]).toEqual([true, true]);
        press(world, "KeyH");
        expect([host.hudShown, server.hudShown]).toEqual([false, false]);
        press(world, "KeyS"); // a control key shows a hidden HUD
        expect([host.hudShown, server.hudShown]).toEqual([true, true]);
    });
});

// @spec NC-ZOO-VIEW-010
test("the frame statistics start when the HUD is shown: frames drawn while it was hidden are not counted", async () => {
    await withExhibit(({ world }) => {
        for (let i = 0; i < 30; i++) world.step(1 / 60);
        expect(hudState(world).frame).toMatchObject({ fps: 0, medianMs: 0, p99Ms: 0 }); // hidden: nothing was computed
        press(world, "KeyH");
        for (let i = 0; i < 90; i++) world.step(1 / 60);
        const { frame } = hudState(world);
        expect(frame.fps).toBeCloseTo(60, 3);
        expect(frame.band).toBe("good");
        expect(frame.medianMs).toBeCloseTo(1000 / 60, 3);
        expect(frame.p99Ms).toBeCloseTo(1000 / 60, 3);
    });
});

// @spec NC-ZOO-VIEW-010
test("the HUD shows the achieved sim tick rate and the skipped ticks over the last second", async () => {
    await withExhibit((x) => {
        const { world, host } = x;
        press(world, "KeyH");
        for (let i = 0; i < 120; i++) world.step(1 / 60); // two seconds at 60 frames and 20 sim ticks a second
        let h = hudState(world);
        expect(Math.abs(h.frame.tickRate - 20)).toBeLessThanOrEqual(1.5);
        expect(h.frame.skippedPerSecond).toBe(0);
        host.skippedTicks += 5; // the server fell behind five times
        world.step(1 / 60);
        h = hudState(world);
        expect(h.frame.skippedPerSecond).toBe(5);
    });
});

// @spec NC-ZOO-VIEW-015
test("when create is answered by fatal the page shows the message on the HUD, builds no scene and sends no further request", async () => {
    await withExhibit(
        ({ world, host, channel }) => {
            expect(host.fatal).toMatch(/nz_create/);
            expect(world.resource(HudView).visible).toBe(true);
            expect(hudState(world).fatal).toBe(host.fatal);
            const sent: string[] = [];
            const send = channel.send.bind(channel);
            channel.send = (request) => (sent.push(request.type), send(request));
            for (let i = 0; i < 12; i++) world.tick();
            world.step(1 / 30);
            press(world, "Space");
            press(world, "KeyH");
            expect(sent).toEqual([]);
        },
        { slotCount: 0, capture: false },
    );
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
