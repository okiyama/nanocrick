import { describe, expect, test } from "bun:test";
import { PALETTES, phaseOf, scheduleAt } from "../src/plugin/palette";
import { CONSTS } from "../src/sim/consts";

const NAMES = ["sunset", "aurora", "flamingo", "ocean", "citrus", "candy", "meadow", "twilight"];
const fract = (v: number) => v - Math.floor(v);
const PERIOD = 45;
const FADE = 12;

describe("palette table", () => {
    // @spec NC-ZOO-VIEW-017
    test("eight palettes with the design's names in schedule order, four colours each, components in [0, 1]", () => {
        expect(PALETTES.map((p) => p.name)).toEqual(NAMES);
        for (const p of PALETTES) {
            expect(p.colors.length, p.name).toBe(4);
            for (const c of p.colors) {
                expect(c.length).toBe(3);
                for (const v of c) {
                    expect(Number.isFinite(v)).toBe(true);
                    expect(v).toBeGreaterThanOrEqual(0);
                    expect(v).toBeLessThanOrEqual(1);
                }
            }
            expect(new Set(p.colors.map((c) => c.join(","))).size, `${p.name} colours are distinct`).toBe(4);
        }
    });
});

describe("palette schedule", () => {
    // @spec NC-ZOO-VIEW-017
    test("a palette holds for 45 s per slot and the schedule is cyclic over the eight palettes", () => {
        for (let k = 0; k < 20; k++) {
            const s = scheduleAt(PERIOD * k + 30); // well after any crossfade
            expect([s.from, s.to, s.blend]).toEqual([k % 8, k % 8, 0]);
        }
        expect(scheduleAt(0)).toEqual({ from: 0, to: 0, blend: 0 });
        expect(scheduleAt(PERIOD * 8 + 30).to).toBe(0);
    });

    // @spec NC-ZOO-VIEW-017
    test("each advance crossfades from the previous palette to the next over 12 s, linearly; there is no fade before the first advance", () => {
        for (let t = 0; t < PERIOD; t += 0.25) expect(scheduleAt(t)).toEqual({ from: 0, to: 0, blend: 0 });
        for (const k of [1, 2, 7, 8, 9]) {
            const start = PERIOD * k;
            for (const d of [0.001, 3, 6, 9, 11.9]) {
                const s = scheduleAt(start + d);
                expect(s.from, `k=${k} d=${d}`).toBe((k - 1) % 8);
                expect(s.to).toBe(k % 8);
                expect(s.blend).toBeCloseTo(d / FADE, 6);
            }
            const after = scheduleAt(start + FADE);
            expect([after.from, after.to, after.blend]).toEqual([k % 8, k % 8, 0]);
        }
    });

    // @spec NC-ZOO-VIEW-017
    test("the crossfade occupies 12 of every 45 seconds and blend stays within [0, 1]", () => {
        let fading = 0;
        const step = 0.01;
        for (let t = PERIOD; t < 9 * PERIOD; t += step) {
            const s = scheduleAt(t);
            expect(s.blend).toBeGreaterThanOrEqual(0);
            expect(s.blend).toBeLessThanOrEqual(1);
            if (s.blend > 0 && s.blend < 1) fading += step;
        }
        expect(fading / 8).toBeCloseTo(FADE, 1); // 8 periods, one crossfade each
    });
});

describe("phaseOf", () => {
    // @spec NC-ZOO-VIEW-017
    test("phase = hash01(slot) + 0.3 × speed / V_MAX + time / 90 + species / 4 + 0.015 × beat, as a cyclic coordinate", () => {
        const expected = (slot: number, speed: number, time: number, species: number, beat: number) =>
            fract(slot * 0.618033988749895) + (0.3 * speed) / CONSTS.V_MAX + time / 90 + species / 4 + 0.015 * beat;
        const cases: [number, number, number, number, number][] = [
            [0, 0, 0, 0, 0], [1, 0, 0, 0, 0], [2, 0, 0, 1, 0], [100, 1500, 0, 2, 0.5], [8191, 3000, 12.5, 3, 1], [5, 0, 90, 0, 0.25], [64, 750, 1234.5, 1, 0.9],
        ];
        for (const [slot, speed, time, species, beat] of cases) {
            const got = phaseOf(slot, speed, time, species, beat);
            const want = expected(slot, speed, time, species, beat);
            expect(fract(got), `${slot},${speed},${time},${species},${beat}`).toBeCloseTo(fract(want), 9);
        }
        expect(fract(phaseOf(1, 0, 0))).toBeCloseTo(0.618033988749895, 12);
        expect(fract(phaseOf(0, CONSTS.V_MAX, 0))).toBeCloseTo(0.3, 12);
        expect(fract(phaseOf(0, 0, 45))).toBeCloseTo(0.5, 12);
    });

    // @spec NC-ZOO-VIEW-017
    test("neighbouring slots differ, faster birds sit later in the gradient, and the whole flock drifts with time", () => {
        expect(fract(phaseOf(10, 0, 0))).not.toBeCloseTo(fract(phaseOf(11, 0, 0)), 3);
        expect(phaseOf(10, CONSTS.V_MAX, 0) - phaseOf(10, 0, 0)).toBeCloseTo(0.3, 12);
        expect(phaseOf(10, 0, 9) - phaseOf(10, 0, 0)).toBeCloseTo(0.1, 12);
    });

    // @spec NC-ZOO-VIEW-017
    test("each species sits a quarter turn further along the gradient, and the beat nudges the whole flock by 0.015 at its peak", () => {
        for (const species of [0, 1, 2, 3]) expect(phaseOf(10, 800, 3, species) - phaseOf(10, 800, 3, 0)).toBeCloseTo(species / 4, 12);
        expect(phaseOf(10, 800, 3, 0, 1) - phaseOf(10, 800, 3, 0, 0)).toBeCloseTo(0.015, 12);
        expect(phaseOf(10, 800, 3, 2, 0.4) - phaseOf(10, 800, 3, 2, 0)).toBeCloseTo(0.006, 12);
        // only the low two bits of anim_state name the species
        expect(fract(phaseOf(7, 0, 0, 5))).toBeCloseTo(fract(phaseOf(7, 0, 0, 1)), 12);
    });
});
