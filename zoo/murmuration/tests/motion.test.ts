import { describe, expect, test } from "bun:test";
import {
    BIRD_SCALE_S,
    BIRD_WING_CHORD_S,
    BIRD_WING_SPAN_S,
    BUG_CHORD_M,
    BUG_FLAP_AMPLITUDE_S,
    BUG_FLAP_RATE_S,
    BUG_LENGTH_M,
    BUG_SPAN_M,
    FLAP_RATE,
    FLAP_RATE_S,
    HARRIER_SCALE,
    HUNTER_SCALE,
    accelerationOf,
    bankAngle,
    beat,
    bugFlapPhase,
    flapPhase,
    hash01,
    hermite,
} from "../src/plugin/motion";

const rad = (deg: number) => (deg * Math.PI) / 180;

describe("wing flap phase", () => {
    // @spec NC-ZOO-VIEW-005
    test("is 7 × time + 2π × hash01(slot) and advances at 7 rad/s for a starling (species 0, the default)", () => {
        expect(FLAP_RATE).toBe(7);
        for (const slot of [0, 1, 64, 4095, 65535]) {
            expect(flapPhase(0, slot)).toBeCloseTo(2 * Math.PI * hash01(slot), 12);
            expect(flapPhase(30, slot) - flapPhase(29, slot)).toBeCloseTo(7, 12);
        }
        expect(hash01(1)).toBeCloseTo(0.618033988749895, 12);
        expect(hash01(2)).toBeCloseTo(0.23606797749979, 12);
    });

    // @spec NC-ZOO-VIEW-005
    test("a bird's flap rate is 7, 9, 10 and 4 rad/s for the species 0..3: the phase is ω[s] × time + 2π × hash01(slot)", () => {
        expect([...FLAP_RATE_S]).toEqual([7, 9, 10, 4]);
        for (const [species, omega] of [7, 9, 10, 4].entries()) {
            for (const slot of [0, 3, 700, 65535]) {
                expect(flapPhase(0, slot, species)).toBeCloseTo(2 * Math.PI * hash01(slot), 12);
                expect(flapPhase(12.5, slot, species) - flapPhase(2.5, slot, species)).toBeCloseTo(10 * omega, 9);
            }
        }
        // only the low two bits of anim_state name the species
        expect(flapPhase(3, 5, 6)).toBeCloseTo(flapPhase(3, 5, 2), 12);
    });

    // @spec NC-ZOO-VIEW-005
    test("a bug's flap rate is 12, 25, 9 and 30 rad/s for butterfly, dragonfly, firefly and bee, with the same phase rule", () => {
        expect([...BUG_FLAP_RATE_S]).toEqual([12, 25, 9, 30]);
        for (const [species, omega] of [12, 25, 9, 30].entries()) {
            for (const slot of [0, 3, 700, 65535]) {
                expect(bugFlapPhase(0, slot, species)).toBeCloseTo(2 * Math.PI * hash01(slot), 12);
                expect(bugFlapPhase(8, slot, species) - bugFlapPhase(3, slot, species)).toBeCloseTo(5 * omega, 9);
            }
        }
    });

    // @spec NC-ZOO-VIEW-005
    test("the shader's flap formula, applied to one slot at a fixed time, gives the same phase for any speed", () => {
        // the formula the vertex function uses, written out: it takes no speed argument
        const shaderFlap = (time: number, slot: number, species: number, _speedMmS: number) => Math.sin(flapPhase(time, slot, species));
        for (const species of [0, 1, 2, 3])
            for (const time of [0.5, 10, 40, 600]) {
                const slow = shaderFlap(time, 700, species, 1550);
                const fast = shaderFlap(time, 700, species, 1650);
                expect(Math.abs(slow - fast), `species ${species} time ${time}`).toBeLessThan(1e-9);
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

describe("species tables", () => {
    // @spec NC-ZOO-VIEW-018
    test("birds are drawn at the uniform scales 1, 0.8, 0.7 and 1.5 for the species 0..3, a hunter at 3 and a harrier at 2.5", () => {
        expect([...BIRD_SCALE_S]).toEqual([1, 0.8, 0.7, 1.5]);
        expect(HUNTER_SCALE).toBe(3);
        expect(HARRIER_SCALE).toBe(2.5);
    });

    // @spec NC-ZOO-VIEW-005, NC-ZOO-VIEW-018
    test("every per-species table has four entries, all positive", () => {
        for (const table of [
            BIRD_SCALE_S, FLAP_RATE_S, BUG_FLAP_RATE_S, BIRD_WING_SPAN_S, BIRD_WING_CHORD_S,
            BUG_LENGTH_M, BUG_SPAN_M, BUG_CHORD_M, BUG_FLAP_AMPLITUDE_S,
        ]) {
            expect(table.length).toBe(4);
            for (const value of table) expect(value).toBeGreaterThan(0);
        }
    });

    // @spec NC-ZOO-VIEW-005, NC-ZOO-VIEW-018
    test("swifts have long narrow wings and gulls wide ones: the swift's wing aspect (span over chord) is the largest of the four species, the gull's the smallest", () => {
        const aspect = [0, 1, 2, 3].map((s) => BIRD_WING_SPAN_S[s]! / BIRD_WING_CHORD_S[s]!);
        expect(aspect[1]).toBe(Math.max(...aspect));
        expect(aspect[3]).toBe(Math.min(...aspect));
        expect(aspect[1]).toBeGreaterThan(1.5 * aspect[0]!);
        expect(aspect[3]).toBeLessThan(0.9 * aspect[0]!);
        expect(BIRD_WING_SPAN_S[0]).toBe(1); // the starling's wing is the mesh as drawn
        expect(BIRD_WING_CHORD_S[0]).toBe(1);
    });

    // @spec NC-ZOO-VIEW-005, NC-ZOO-VIEW-018
    test("bugs are paper-garden sized: a butterfly spans about 0.3 m, a dragonfly is about 0.35 m long, a bee and a firefly about 0.12 m", () => {
        expect(BUG_SPAN_M[0]).toBeCloseTo(0.3, 1);
        expect(BUG_LENGTH_M[1]).toBeCloseTo(0.35, 2);
        expect(BUG_LENGTH_M[2]).toBeCloseTo(0.12, 2);
        expect(BUG_LENGTH_M[3]).toBeCloseTo(0.12, 2);
        expect(BUG_SPAN_M[2]!).toBeLessThanOrEqual(0.15);
        expect(BUG_SPAN_M[3]!).toBeLessThanOrEqual(0.15);
    });

    // @spec NC-ZOO-VIEW-005
    test("a butterfly's wings are wide, a dragonfly's long and narrow with a fast shallow flap, a bee's the fastest", () => {
        const aspect = [0, 1, 2, 3].map((s) => BUG_SPAN_M[s]! / BUG_CHORD_M[s]!);
        expect(aspect[0]).toBe(Math.min(...aspect)); // butterfly: wide
        expect(aspect[1]).toBe(Math.max(...aspect)); // dragonfly: long and narrow
        expect(BUG_FLAP_AMPLITUDE_S[1]).toBe(Math.min(...BUG_FLAP_AMPLITUDE_S)); // shallow
        expect(BUG_FLAP_AMPLITUDE_S[0]).toBe(Math.max(...BUG_FLAP_AMPLITUDE_S)); // a butterfly's flap is the deepest
        expect(BUG_FLAP_RATE_S[3]).toBe(Math.max(...BUG_FLAP_RATE_S)); // bee: fast
        expect(BUG_FLAP_RATE_S[1]).toBeGreaterThan(BUG_FLAP_RATE_S[0]!);
    });
});

describe("the beat (zoo-design.md §8.2 Colour)", () => {
    // @spec NC-ZOO-VIEW-017
    test("beat(time) = e^(−5 × fract(1.2 × time)): it jumps to 1 on every beat of the 72-per-minute metronome and decays over the beat", () => {
        const period = 1 / 1.2; // 72 beats per minute
        for (let k = 0; k < 6; k++) {
            const onBeat = beat(k * period + 1e-9);
            expect(onBeat, `beat ${k}`).toBeGreaterThan(0.999999);
            expect(onBeat).toBeLessThanOrEqual(1);
            expect(beat(k * period + 0.5 * period)).toBeCloseTo(Math.exp(-2.5), 9);
            expect(beat((k + 1) * period - 1e-9)).toBeCloseTo(Math.exp(-5), 6); // the end of the beat: the envelope is nearly spent
        }
        expect(beat(0)).toBe(1);
    });

    // @spec NC-ZOO-VIEW-017
    test("within a beat the envelope only falls and stays in (0, 1]; the next beat restores it", () => {
        let previous = Infinity;
        for (let t = 0; t < 0.83; t += 0.01) {
            const b = beat(t);
            expect(b).toBeGreaterThan(0);
            expect(b).toBeLessThanOrEqual(1);
            expect(b).toBeLessThan(previous);
            previous = b;
        }
        expect(beat(0.8333334)).toBeGreaterThan(0.99); // the next beat
        expect(beat(7.5)).toBeCloseTo(Math.exp(-5 * (1.2 * 7.5 - Math.floor(1.2 * 7.5))), 12);
    });
});

describe("cubic Hermite interpolation (zoo-design.md §8.2)", () => {
    // @spec NC-ZOO-VIEW-005
    test("p(0) = p_0 and p(1) = p_1, leaving p_0 along m_0 and arriving at p_1 along m_1", () => {
        const [p0, m0, p1, m1] = [2, 0.15, 3.1, -0.4];
        expect(hermite(p0, m0, p1, m1, 0)).toBe(p0);
        expect(hermite(p0, m0, p1, m1, 1)).toBe(p1);
        const eps = 1e-6;
        expect((hermite(p0, m0, p1, m1, eps) - p0) / eps).toBeCloseTo(m0, 4);
        expect((p1 - hermite(p0, m0, p1, m1, 1 - eps)) / eps).toBeCloseTo(m1, 4);
    });

    // @spec NC-ZOO-VIEW-005
    test("the basis is (2α³ − 3α² + 1) p_0 + (α³ − 2α² + α) m_0 + (−2α³ + 3α²) p_1 + (α³ − α²) m_1", () => {
        const [p0, m0, p1, m1] = [-1, 0.2, 4, 0.7];
        for (const a of [0.1, 0.25, 0.5, 0.75, 0.9]) {
            const want =
                (2 * a ** 3 - 3 * a ** 2 + 1) * p0 + (a ** 3 - 2 * a ** 2 + a) * m0 + (-2 * a ** 3 + 3 * a ** 2) * p1 + (a ** 3 - a ** 2) * m1;
            expect(hermite(p0, m0, p1, m1, a)).toBeCloseTo(want, 12);
        }
    });

    // @spec NC-ZOO-VIEW-005
    test("a uniform flight (equal velocities, p_1 = p_0 + m) is the straight line p_0 + α m; zero velocities make a smoothstep", () => {
        for (const a of [0, 0.2, 0.5, 0.9, 1]) {
            expect(hermite(1, 0.3, 1.3, 0.3, a)).toBeCloseTo(1 + 0.3 * a, 12);
            expect(hermite(0, 0, 1, 0, a)).toBeCloseTo(3 * a * a - 2 * a ** 3, 12);
        }
    });
});

describe("banking (zoo-design.md §8.2)", () => {
    const EAST: [number, number, number] = [1, 0, 0]; // render coordinates (x, up, z): the bird's right-hand side is +z
    const G = 9.81;

    // @spec NC-ZOO-VIEW-005
    test("the acceleration between two tables is (v_1 − v_0) / 0.05 s: velocities in mm/s give m/s²", () => {
        const a = accelerationOf([3000, 0, 0], [3000, 0, 1000]);
        expect(a[0]).toBeCloseTo(0, 12);
        expect(a[1]).toBeCloseTo(0, 12);
        expect(a[2]).toBeCloseTo(20, 9); // 1000 mm/s per 0.05 s = 20 m/s²
    });

    // @spec NC-ZOO-VIEW-005
    test("the roll is atan(a_lat / 9.81): a lateral push to the right rolls positive, to the left negative, none for straight or fore-and-aft acceleration", () => {
        expect(bankAngle(EAST, [0, 0, G * 0.5])).toBeCloseTo(Math.atan(0.5), 12);
        expect(bankAngle(EAST, [0, 0, -G * 0.5])).toBeCloseTo(-Math.atan(0.5), 12);
        expect(bankAngle(EAST, [0, 0, 0])).toBe(0);
        expect(bankAngle(EAST, [3, 0, 0])).toBeCloseTo(0, 12); // along the heading is not lateral
        expect(bankAngle(EAST, [0, 5, 0])).toBeCloseTo(0, 12); // nor is vertical
        // lateral means perpendicular to the heading in the horizontal plane, whatever the heading
        const north: [number, number, number] = [0, 0, -1];
        expect(bankAngle(north, [G * 0.25, 0, 0])).toBeCloseTo(Math.atan(0.25), 12); // east is to the right of a bird flying north
        const climbing: [number, number, number] = [Math.cos(rad(40)), Math.sin(rad(40)), 0];
        expect(bankAngle(climbing, [0, 0, G * 0.25])).toBeCloseTo(Math.atan(0.25), 12);
    });

    // @spec NC-ZOO-VIEW-005
    test("the roll is clamped to ±50°", () => {
        expect(bankAngle(EAST, [0, 0, 100])).toBeCloseTo(rad(50), 12);
        expect(bankAngle(EAST, [0, 0, -100])).toBeCloseTo(-rad(50), 12);
        expect(bankAngle(EAST, [0, 0, G * Math.tan(rad(49)) * 0.999])).toBeLessThan(rad(49));
        expect(Math.abs(bankAngle(EAST, [0, 0, G * Math.tan(rad(45))]))).toBeCloseTo(rad(45), 12);
    });

    // @spec NC-ZOO-VIEW-005
    test("a bird flying straight up or down has no horizontal heading and so no roll", () => {
        expect(bankAngle([0, 1, 0], [0, 0, 5])).toBe(0);
        expect(bankAngle([0, -1, 0], [3, 0, 0])).toBe(0);
    });
});
