import { describe, expect, test } from "bun:test";
import {
    CameraRig,
    CENTRE_TAU_S,
    eyeGround,
    FOV_DEG,
    flockTargets,
    lag,
    SPREAD_TAU_S,
    type FlockStats,
} from "../src/plugin/camera";
import { CONSTS } from "../src/sim/consts";

const rad = (deg: number) => (deg * Math.PI) / 180;
const SUMMIT_CRUISE: [number, number, number] = [0, CONSTS.Z_CRUISE * 1e-6, 0];
const flat = () => 0;
const rig = () => new CameraRig(SUMMIT_CRUISE, 2);

describe("first-order lag (zoo-design.md §8.8)", () => {
    // @spec NC-ZOO-VIEW-020
    test("x += (target - x) * (1 - exp(-dt / tau)) with tau 2.5 s for the centre and 5 s for the spread", () => {
        expect(CENTRE_TAU_S).toBe(2.5);
        expect(SPREAD_TAU_S).toBe(5);
        expect(lag(0, 10, 2.5, 2.5)).toBeCloseTo(10 * (1 - Math.exp(-1)), 12);
        expect(lag(4, 10, 5, 2.5)).toBeCloseTo(4 + 6 * (1 - Math.exp(-2)), 12);
        expect(lag(7, 7, 3, 5)).toBe(7);
        expect(lag(3, -9, 1, 5)).toBeCloseTo(3 - 12 * (1 - Math.exp(-0.2)), 12);
    });

    // @spec NC-ZOO-VIEW-020
    test("a zero step does not move, a move starts at once, and it settles from one side without overshooting", () => {
        expect(lag(1, 5, 0, 2.5)).toBe(1);
        let x = 0;
        let previous = 0;
        let previousStep = Infinity;
        for (let i = 0; i < 200; i++) {
            x = lag(x, 10, 1 / 60, 2.5);
            expect(x).toBeGreaterThan(previous); // starts at once, keeps moving
            expect(x).toBeLessThan(10); // never overshoots
            expect(x - previous).toBeLessThan(previousStep + 1e-15); // fast in, slow out
            previousStep = x - previous;
            previous = x;
        }
        expect(lag(0, 10, 1e6, 2.5)).toBeCloseTo(10, 9); // a huge frame step lands on the target, not past it
        expect(lag(0, 10, 1e6, 2.5)).toBeLessThanOrEqual(10);
    });

    // @spec NC-ZOO-VIEW-020
    test("two half steps equal one whole step (the lag is exact for any frame rate)", () => {
        const whole = lag(0, 10, 0.5, 2.5);
        const halves = lag(lag(0, 10, 0.25, 2.5), 10, 0.25, 2.5);
        expect(halves).toBeCloseTo(whole, 12);
    });
});

describe("CameraRig (zoo-design.md §8.8)", () => {
    // @spec NC-ZOO-VIEW-020, NC-ZOO-VIEW-021
    test("starts with centre and targets at the summit at Z_CRUISE and a spread of 2 m", () => {
        const r = rig();
        expect(r.centre).toEqual(SUMMIT_CRUISE);
        expect(r.centreTarget).toEqual(SUMMIT_CRUISE);
        expect(r.spread).toBe(2);
        expect(r.spreadTarget).toBe(2);
    });

    // @spec NC-ZOO-VIEW-020
    test("the opening pose at time 0: eye at c + d (cos12° cos90°, sin12°, cos12° sin90°) with d = clamp(5 * 2 m, 10 m, 26 m) = 10 m, looking at c, +y up, vfov 50°", () => {
        const pose = rig().advance(0, 0, flat);
        expect(pose.eye[0]).toBeCloseTo(0, 12);
        expect(pose.eye[1]).toBeCloseTo(SUMMIT_CRUISE[1] + 10 * Math.sin(rad(12)), 12);
        expect(pose.eye[2]).toBeCloseTo(10 * Math.cos(rad(12)), 12);
        expect(pose.centre).toEqual(SUMMIT_CRUISE);
        expect(pose.up).toEqual([0, 1, 0]);
        expect(pose.fov).toBe(50);
        expect(FOV_DEG).toBe(50);
    });

    // @spec NC-ZOO-VIEW-020
    test("the azimuth is 90° + 360° * time / 180 s: a quarter turn per 45 s, a full turn per 180 s", () => {
        const r = rig();
        const at = (time: number) => r.advance(0, time, flat).eye;
        const d = 10;
        const horizontal = Math.cos(rad(12)) * d;
        const [c0, c1] = [SUMMIT_CRUISE[1], Math.sin(rad(12)) * d];
        const quarter = at(45); // phi = 180°
        expect(quarter[0]).toBeCloseTo(-horizontal, 9);
        expect(quarter[2]).toBeCloseTo(0, 9);
        expect(quarter[1]).toBeCloseTo(c0 + c1, 9);
        const half = at(90); // phi = 270°
        expect(half[0]).toBeCloseTo(0, 9);
        expect(half[2]).toBeCloseTo(-horizontal, 9);
        const turn = at(180);
        const start = at(0);
        for (let i = 0; i < 3; i++) expect(turn[i]!).toBeCloseTo(start[i]!, 9);
        const eighth = at(22.5); // phi = 135°
        expect(eighth[0]).toBeCloseTo(horizontal * Math.cos(rad(135)), 9);
        expect(eighth[2]).toBeCloseTo(horizontal * Math.sin(rad(135)), 9);
    });

    // @spec NC-ZOO-VIEW-020
    test("the distance is 5 * the smoothed spread clamped to [10 m, 26 m]", () => {
        const distance = (spread: number) => {
            const r = new CameraRig([0, 20, 0], spread);
            const eye = r.advance(0, 0, flat).eye;
            return Math.hypot(eye[0] - 0, eye[1] - 20, eye[2] - 0);
        };
        expect(distance(0.5)).toBeCloseTo(10, 9);
        expect(distance(1.4)).toBeCloseTo(10, 9);
        expect(distance(2)).toBeCloseTo(10, 9);
        expect(distance(2.4)).toBeCloseTo(12, 9);
        expect(distance(4.2)).toBeCloseTo(21, 9);
        expect(distance(5.2)).toBeCloseTo(26, 9);
        expect(distance(40)).toBeCloseTo(26, 9);
    });

    // @spec NC-ZOO-VIEW-020
    test("advance(dt) moves the smoothed centre and spread toward their targets by the lag with tau 2.5 s and 5 s, then places the eye from the moved values", () => {
        const r = rig();
        r.centreTarget = [10, 20, -6];
        r.spreadTarget = 3;
        r.spread = 2.5; // 5 * 2.5 = 12.5 m: above the floor, so the distance follows the spread
        const pose = r.advance(2.5, 0, flat);
        const kc = 1 - Math.exp(-1);
        const ks = 1 - Math.exp(-0.5);
        expect(r.centre[0]).toBeCloseTo(10 * kc, 12);
        expect(r.centre[1]).toBeCloseTo(SUMMIT_CRUISE[1] + (20 - SUMMIT_CRUISE[1]) * kc, 12);
        expect(r.centre[2]).toBeCloseTo(-6 * kc, 12);
        expect(r.spread).toBeCloseTo(2.5 + (3 - 2.5) * ks, 12);
        expect(pose.centre).toEqual(r.centre);
        const d = Math.max(10, Math.min(26, 5 * r.spread));
        expect(pose.eye[2]).toBeCloseTo(r.centre[2] + d * Math.cos(rad(12)), 12);
        expect(pose.eye[1]).toBeCloseTo(r.centre[1] + d * Math.sin(rad(12)), 12);
        // the targets themselves are not smoothed
        expect(r.centreTarget).toEqual([10, 20, -6]);
        expect(r.spreadTarget).toBe(3);
    });

    // @spec NC-ZOO-VIEW-020
    test("the eye is lifted to at least the ground at its horizontal position plus 1.5 m, and only when it would be lower", () => {
        const r = new CameraRig([0, 3, 0], 2);
        let asked: [number, number] | undefined;
        const hill = (x: number, z: number) => {
            asked = [x, z];
            return 8;
        };
        const lifted = r.advance(0, 0, hill);
        expect(asked![0]).toBeCloseTo(lifted.eye[0], 12);
        expect(asked![1]).toBeCloseTo(lifted.eye[2], 12);
        expect(lifted.eye[1]).toBe(8 + 1.5);
        expect(lifted.centre).toEqual([0, 3, 0]); // it still looks at c
        const high = r.advance(0, 0, () => 0.5);
        expect(high.eye[1]).toBeCloseTo(3 + 10 * Math.sin(rad(12)), 12);
        const exactly = r.advance(0, 0, () => 3 + 10 * Math.sin(rad(12)) - 1.5);
        expect(exactly.eye[1]).toBeCloseTo(3 + 10 * Math.sin(rad(12)), 9);
    });

    // @spec NC-ZOO-VIEW-020
    test("advance takes no pointer input: the signature is (dt, time, ground) and the pose follows only them", () => {
        expect(CameraRig.prototype.advance.length).toBe(3);
        const a = rig().advance(0.016, 12.5, flat);
        const b = rig().advance(0.016, 12.5, flat);
        expect(a).toEqual(b);
    });
});

describe("flock stats to camera targets (zoo-design.md §8.8)", () => {
    const stats = (n: number, cx: number, cy: number, cz: number, r: number): FlockStats => ({ n, cx, cy, cz, r });

    // @spec NC-ZOO-VIEW-021
    test("with n > 0 the centre target is the centroid in render metres (x, z, -y) and the spread target is r in metres", () => {
        const t = flockTargets(stats(3, 1_000_000, 2_000_000, 3_000_000, 4_500_000))!;
        expect(t.centre[0]).toBeCloseTo(1, 12);
        expect(t.centre[1]).toBeCloseTo(3, 12);
        expect(t.centre[2]).toBeCloseTo(-2, 12);
        expect(t.spread).toBeCloseTo(4.5, 12);
        const neg = flockTargets(stats(1, -2_500_000, -7_000_000, 11_534_336, 0))!;
        expect(neg.centre[0]).toBeCloseTo(-2.5, 12);
        expect(neg.centre[1]).toBeCloseTo(11.534336, 12);
        expect(neg.centre[2]).toBeCloseTo(7, 12);
        expect(neg.spread).toBe(0);
    });

    // @spec NC-ZOO-VIEW-021
    test("with n = 0 there are no targets, and observing leaves the rig's targets as they were", () => {
        expect(flockTargets(stats(0, 0, 0, 0, 0))).toBeUndefined();
        const r = rig();
        r.observe(stats(2, 5_000_000, 1_000_000, 9_000_000, 3_000_000));
        const centre = [...r.centreTarget];
        r.observe(stats(0, 0, 0, 0, 0));
        expect(r.centreTarget).toEqual(centre as [number, number, number]);
        expect(r.spreadTarget).toBeCloseTo(3, 12);
        expect(r.centre).toEqual(SUMMIT_CRUISE); // observing never moves the smoothed values
        expect(r.spread).toBe(2);
    });

    // @spec NC-ZOO-VIEW-021
    test("before the first observation the targets are the summit at Z_CRUISE and 2 m", () => {
        const r = rig();
        expect(r.centreTarget).toEqual([0, CONSTS.Z_CRUISE * 1e-6, 0]);
        expect(r.spreadTarget).toBe(2);
    });
});

describe("the ground under the eye (zoo-design.md §8.8)", () => {
    const LIMIT_W = 64 * CONSTS.W;

    // @spec NC-ZOO-VIEW-020
    test("eyeGround maps a render position (x, z) to the module's (x, -z) in micrometres, truncated toward zero, and returns metres", () => {
        const seen: [number, number][] = [];
        const ground = eyeGround((x, y) => (seen.push([x, y]), 2_500_000), LIMIT_W);
        expect(ground(1.9999999, 3.0000019)).toBeCloseTo(2.5, 12);
        expect(seen[0]).toEqual([1_999_999, -3_000_001]);
        ground(-1.9999999, -3.0000019);
        expect(seen[1]).toEqual([-1_999_999, 3_000_001]);
        ground(0.0000004, -0.0000004);
        expect(seen[2]![0]).toBe(0);
        expect(seen[2]![1]).toBe(0);
        expect(Object.is(seen[2]![1], -0)).toBe(false);
    });

    // @spec NC-ZOO-VIEW-020
    test("eyeGround clamps the horizontal position to [-64W, 64W] on both axes before the call", () => {
        const seen: [number, number][] = [];
        const ground = eyeGround((x, y) => (seen.push([x, y]), 0), LIMIT_W);
        ground(5000, 5000);
        ground(-5000, -5000);
        ground(1073.741824, -1073.741824);
        expect(seen[0]).toEqual([LIMIT_W, -LIMIT_W]);
        expect(seen[1]).toEqual([-LIMIT_W, LIMIT_W]);
        expect(seen[2]).toEqual([LIMIT_W, LIMIT_W]);
    });
});
