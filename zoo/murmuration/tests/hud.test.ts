import { describe, expect, test } from "bun:test";
import { HUD_KEYS, LEGEND } from "../src/plugin/hud";

describe("HUD control legend", () => {
    const keys = LEGEND.map(([key]) => key);
    const text = LEGEND.map(([key, what]) => `${key} ${what}`).join("\n");

    // @spec NC-ZOO-VIEW-010
    test("lists KeyH (show or hide the HUD) among the controls", () => {
        expect(keys.some((key) => key.split(/\s*[/ ]\s*/).includes("H"))).toBe(true);
        expect(LEGEND.find(([key]) => key === "H")?.[1]).toMatch(/hud/i);
    });

    // @spec NC-ZOO-VIEW-010
    test("no longer lists KeyB, the beacon, or the drag and wheel hints", () => {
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
