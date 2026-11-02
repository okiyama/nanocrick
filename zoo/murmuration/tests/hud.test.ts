import { describe, expect, test } from "bun:test";
import { HUD_KEYS, hudRows, LEGEND, type HudState } from "../src/plugin/hud";

describe("HUD control legend", () => {
    const keys = LEGEND.map(([key]) => key);
    const text = LEGEND.map(([key, what]) => `${key} ${what}`).join("\n");

    // @spec NC-ZOO-VIEW-010
    test("lists KeyH (show or hide the HUD) among the controls", () => {
        expect(keys.some((key) => key.split(/\s*[/ ]\s*/).includes("H"))).toBe(true);
        expect(LEGEND.find(([key]) => key === "H")?.[1]).toMatch(/hud/i);
    });

    // @spec NC-ZOO-VIEW-010
    test("lists neither KeyB nor a beacon nor drag and wheel hints, none of which exist", () => {
        expect(keys.some((key) => key.split(/\s*[/ ]\s*/).includes("B"))).toBe(false);
        expect(text).not.toMatch(/beacon/i);
        expect(text).not.toMatch(/drag|wheel|look around|zoom/i);
    });

    // @spec NC-ZOO-VIEW-010
    test("still lists the other controls: Space, P, E, X, V, T, S / L, I, K", () => {
        const flat = keys.join(" ");
        for (const key of ["Space", "P", "E", "X", "V", "T", "S", "L", "I", "K"]) expect(flat.split(/\s*[/ ]\s*/)).toContain(key);
    });
});

describe("HUD reveal keys", () => {
    // @spec NC-ZOO-VIEW-010
    test("every key of the zoo-design.md §8.3 table except KeyH shows a hidden HUD", () => {
        expect([...HUD_KEYS].sort()).toEqual(
            ["ArrowLeft", "ArrowRight", "Enter", "Escape", "KeyE", "KeyI", "KeyK", "KeyL", "KeyP", "KeyS", "KeyT", "KeyV", "KeyX", "Space"].sort(),
        );
        expect(HUD_KEYS.has("KeyH")).toBe(false);
        expect(HUD_KEYS.has("KeyB")).toBe(false);
    });
});

describe("HUD rows", () => {
    const state: HudState = {
        tick: 412n,
        epoch: 10n,
        alive: [4096, 1, 512, 28],
        species: [2043, 1100, 612, 341],
        following: "swifts",
        logBase: 0,
        stateRoot: "ab".repeat(32),
        dlqCount: 0n,
        lastDlqReasonName: "none",
        lastDlqReason: "none",
        windowLow: 400n,
        windowHigh: 412n,
        audioDropped: 0n,
        palette: "ocean",
        timeOfDay: "10:48",
        slotCount: 8192,
        frame: { fps: 144, band: "target", medianMs: 6.9, p99Ms: 7.4, tickRate: 20, skippedPerSecond: 0 },
        tickMs: 3.2,
        verifyLine: "",
        scrubTick: undefined,
        fatal: undefined,
    };
    const value = (label: string, s: HudState = state) => hudRows(s).find((r) => r.label === label)?.value;

    // @spec NC-ZOO-VIEW-010
    test("shows the alive counts per entity type and, beside them, per bird species", () => {
        expect(value("alive")).toBe("4096 boids · 1 pred · 512 bugs · 28 trees");
        expect(value("birds")).toBe("2043 starlings · 1100 swifts · 612 finches · 341 gulls");
    });

    // @spec NC-ZOO-VIEW-010
    test("names the flock the camera follows, the palette and the time of day", () => {
        expect(value("following")).toBe("swifts");
        expect(value("following", { ...state, following: "all birds" })).toBe("all birds");
        expect(value("palette")).toBe("ocean");
        expect(value("time of day")).toBe("10:48");
    });

    // @spec NC-ZOO-VIEW-010
    test("shows tick, epoch, slots, log base, window, DLQ, audio drops, the frame statistics and the sim rate", () => {
        const labels = hudRows(state).map((r) => r.label);
        for (const label of ["tick", "epoch", "slots", "log base", "rollback window", "dlq", "audio dropped", "fps", "frame time", "server tick", "sim rate"])
            expect(labels, label).toContain(label);
        expect(value("fps")).toBe("144 · target");
        expect(value("rollback window")).toBe("[400, 412]");
    });

    // @spec NC-ZOO-VIEW-011
    test("while the scrub is active the tick row is the scrub tick, out of the live one", () => {
        const rows = hudRows({ ...state, scrubTick: 405n });
        expect(rows[0]).toMatchObject({ label: "scrub tick", value: "405 / 412" });
    });
});
