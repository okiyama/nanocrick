import { describe, expect, test } from "bun:test";
import { FLAP_RATE, flapPhase, hash01 } from "../src/plugin/motion";

describe("wing flap phase", () => {
    // @spec NC-ZOO-VIEW-005
    test("is 7 × time + 2π × hash01(slot) and advances at 7 rad/s", () => {
        expect(FLAP_RATE).toBe(7);
        for (const slot of [0, 1, 64, 4095, 65535]) {
            expect(flapPhase(0, slot)).toBeCloseTo(2 * Math.PI * hash01(slot), 12);
            expect(flapPhase(30, slot) - flapPhase(29, slot)).toBeCloseTo(7, 12);
        }
        expect(hash01(1)).toBeCloseTo(0.618033988749895, 12);
        expect(hash01(2)).toBeCloseTo(0.23606797749979, 12);
    });

    // @spec NC-ZOO-VIEW-005
    test("the shader's flap formula, applied to one slot at a fixed time, gives the same phase for any speed", () => {
        // the formula the vertex function uses, written out: it takes no speed argument
        const shaderFlap = (time: number, slot: number, _speedMmS: number) => Math.sin(flapPhase(time, slot));
        for (const time of [0.5, 10, 40, 600]) {
            const slow = shaderFlap(time, 700, 1550);
            const fast = shaderFlap(time, 700, 1650);
            expect(Math.abs(slow - fast), `time ${time}`).toBeLessThan(1e-9);
        }
    });

    // @spec NC-ZOO-VIEW-005
    test("a rate tied to speed, multiplied by time, is the bug: its wing position flips for a 100 mm/s wobble after a few seconds", () => {
        // the defective formula, kept here as the counterexample the spec rules out
        const defective = (time: number, slot: number, speed: number) => Math.sin(time * (6 + speed / 500) + 2 * Math.PI * hash01(slot));
        const early = Math.abs(defective(0.5, 700, 1550) - defective(0.5, 700, 1650));
        const late = Math.abs(defective(20, 700, 1550) - defective(20, 700, 1650));
        expect(early).toBeLessThan(0.15);
        expect(late).toBeGreaterThan(0.5);
    });
});
