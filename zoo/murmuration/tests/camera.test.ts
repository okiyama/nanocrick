import { describe, expect, test } from "bun:test";
import {
    CameraRig,
    CENTRE_EASE,
    DISTANCE_MAX_M,
    DISTANCE_MIN_M,
    easeCentre,
    easeTau,
    easeTo,
    elevationDeg,
    eyeGround,
    FLOCK_NAMES,
    flockTargets,
    followedFlock,
    FOV_DEG,
    INTEREST_SEGMENT_S,
    lag,
    MIN_FLOCK,
    orbitDistance,
    SPREAD_EASE,
    type FlockStats,
} from "../src/plugin/camera";
import { CONSTS } from "../src/sim/consts";

const rad = (deg: number) => (deg * Math.PI) / 180;
const SUMMIT_CRUISE: [number, number, number] = [0, CONSTS.Z_CRUISE * 1e-6, 0];
const flat = () => 0;
const rig = () => new CameraRig(SUMMIT_CRUISE, 2);
/** The elevation of the eye above the centre, degrees, written out from the design: 12° + 6° × sin(2π × time / 420 s). */
const elevationAt = (time: number) => 12 + 6 * Math.sin((2 * Math.PI * time) / 420);

describe("first-order lag (zoo-design.md §8.8)", () => {
    // @spec NC-ZOO-VIEW-020
    test("x += (target - x) * (1 - exp(-dt / tau))", () => {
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

describe("the asymmetric ease (zoo-design.md §8.8)", () => {
    // @spec NC-ZOO-VIEW-020
    test("the centre eases between 1.5 s (far) and 8 s (near) over 5 m, the spread between 2 s and 10 s over 3 m", () => {
        expect(CENTRE_EASE).toEqual({ fast: 1.5, slow: 8, distance: 5 });
        expect(SPREAD_EASE).toEqual({ fast: 2, slow: 10, distance: 3 });
    });

    // @spec NC-ZOO-VIEW-020
    test("τ = τ_slow + (τ_fast − τ_slow) × clamp(|target − x| / D, 0, 1): slow when arrived, fast from D out, linear between", () => {
        expect(easeTau(0, CENTRE_EASE)).toBe(8);
        expect(easeTau(5, CENTRE_EASE)).toBe(1.5);
        expect(easeTau(50, CENTRE_EASE)).toBe(1.5);
        expect(easeTau(2.5, CENTRE_EASE)).toBeCloseTo(4.75, 12);
        expect(easeTau(1, CENTRE_EASE)).toBeCloseTo(8 + (1.5 - 8) * 0.2, 12);
        expect(easeTau(0, SPREAD_EASE)).toBe(10);
        expect(easeTau(3, SPREAD_EASE)).toBe(2);
        expect(easeTau(30, SPREAD_EASE)).toBe(2);
        expect(easeTau(1.5, SPREAD_EASE)).toBeCloseTo(6, 12);
        expect(easeTau(-4, SPREAD_EASE)).toBe(10); // a distance is never negative; the clamp holds anyway
    });

    // @spec NC-ZOO-VIEW-020
    test("a scalar moves by the first-order lag with the τ of its gap at the start of the step", () => {
        const gap = 1.2;
        const tau = easeTau(gap, SPREAD_EASE);
        expect(easeTo(2, 2 + gap, 0.25, SPREAD_EASE)).toBeCloseTo(lag(2, 2 + gap, 0.25, tau), 12);
        expect(easeTo(5, 1, 0.25, SPREAD_EASE)).toBeCloseTo(lag(5, 1, 0.25, easeTau(4, SPREAD_EASE)), 12); // from above, too
        expect(easeTo(3, 3, 1, SPREAD_EASE)).toBe(3);
        expect(easeTo(3, 9, 0, SPREAD_EASE)).toBe(3);
    });

    // @spec NC-ZOO-VIEW-020
    test("the centre uses the vector distance: one τ for all three axes, so the centre travels along the straight line to its target", () => {
        const from: [number, number, number] = [1, 2, 3];
        const to: [number, number, number] = [1 + 3, 2 + 0, 3 + 4]; // 5 m away: the fast end of the ease
        const moved = easeCentre(from, to, 0.5);
        const k = 1 - Math.exp(-0.5 / 1.5);
        for (let i = 0; i < 3; i++) expect(moved[i]!).toBeCloseTo(from[i]! + (to[i]! - from[i]!) * k, 12);
        // 1 m away (0.6, 0, 0.8): τ = 8 − 6.5 × 0.2 for every axis
        const near = easeCentre([0, 0, 0], [0.6, 0, 0.8], 1);
        const kn = 1 - Math.exp(-1 / easeTau(1, CENTRE_EASE));
        expect(near[0]).toBeCloseTo(0.6 * kn, 12);
        expect(near[1]).toBe(0);
        expect(near[2]).toBeCloseTo(0.8 * kn, 12);
    });

    // @spec NC-ZOO-VIEW-020
    test("a move starts briskly when the target is far and softly when it is near; a far target closes faster per second than a near one", () => {
        const far = easeCentre([0, 0, 0], [20, 0, 0], 1)[0]! / 20;
        const near = easeCentre([0, 0, 0], [0.2, 0, 0], 1)[0]! / 0.2;
        expect(far).toBeCloseTo(1 - Math.exp(-1 / 1.5), 12);
        expect(near).toBeCloseTo(1 - Math.exp(-1 / easeTau(0.2, CENTRE_EASE)), 12);
        expect(far).toBeGreaterThan(2 * near);
    });

    // @spec NC-ZOO-VIEW-020
    test("it never overshoots: any frame step, from any side, lands between the position and the target and approaches it every frame", () => {
        for (const dt of [1 / 240, 1 / 60, 0.25, 3, 90, 1e6]) {
            let x: [number, number, number] = [-7, 30, 4];
            const target: [number, number, number] = [2, -5, 9];
            let s = 20;
            const spreadTarget = 3;
            for (let i = 0; i < 60; i++) {
                const before = Math.hypot(target[0] - x[0], target[1] - x[1], target[2] - x[2]);
                x = easeCentre(x, target, dt);
                const after = Math.hypot(target[0] - x[0], target[1] - x[1], target[2] - x[2]);
                expect(after, `dt ${dt} frame ${i}`).toBeLessThanOrEqual(before);
                const spread = easeTo(s, spreadTarget, dt, SPREAD_EASE);
                expect(spread).toBeGreaterThanOrEqual(spreadTarget);
                expect(spread).toBeLessThanOrEqual(s);
                s = spread;
            }
        }
        // from below, too
        let low = 0;
        for (let i = 0; i < 500; i++) {
            const next = easeTo(low, 4, 1 / 60, SPREAD_EASE);
            expect(next).toBeGreaterThan(low);
            expect(next).toBeLessThan(4);
            low = next;
        }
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
    test("the opening pose at time 0: eye at c + d (cos12° cos90°, sin12°, cos12° sin90°) with d = clamp(5 * 2 m, 10 m, 30 m) = 10 m, looking at c, +y up, vfov 50°", () => {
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
    test("the elevation is 12° + 6° × sin(2π × time / 420 s): 12° at time 0, 18° at 105 s, 12° at 210 s, 6° at 315 s and 12° again at 420 s", () => {
        expect(elevationDeg(0)).toBeCloseTo(12, 12);
        expect(elevationDeg(105)).toBeCloseTo(18, 12);
        expect(elevationDeg(210)).toBeCloseTo(12, 12);
        expect(elevationDeg(315)).toBeCloseTo(6, 12);
        expect(elevationDeg(420)).toBeCloseTo(12, 9);
        for (const t of [1, 33.3, 180, 777]) expect(elevationDeg(t)).toBeCloseTo(elevationAt(t), 12);
        // the eye follows it: at 105 s it stands d × sin 18° above the centre
        const pose = rig().advance(0, 105, flat);
        expect(pose.eye[1] - pose.centre[1]).toBeCloseTo(10 * Math.sin(rad(18)), 12);
        const horizontal = Math.hypot(pose.eye[0] - pose.centre[0], pose.eye[2] - pose.centre[2]);
        expect(horizontal).toBeCloseTo(10 * Math.cos(rad(18)), 12);
        const low = rig().advance(0, 315, flat);
        expect(low.eye[1] - low.centre[1]).toBeCloseTo(10 * Math.sin(rad(6)), 12);
    });

    // @spec NC-ZOO-VIEW-020
    test("the azimuth is 90° + 360° * time / 180 s: a quarter turn per 45 s, a full turn per 180 s", () => {
        const r = rig();
        const at = (time: number) => r.advance(0, time, flat).eye;
        const d = 10;
        const horizontal = (time: number) => Math.cos(rad(elevationAt(time))) * d;
        const quarter = at(45); // phi = 180°
        expect(quarter[0]).toBeCloseTo(-horizontal(45), 9);
        expect(quarter[2]).toBeCloseTo(0, 9);
        expect(quarter[1]).toBeCloseTo(SUMMIT_CRUISE[1] + Math.sin(rad(elevationAt(45))) * d, 9);
        const half = at(90); // phi = 270°
        expect(half[0]).toBeCloseTo(0, 9);
        expect(half[2]).toBeCloseTo(-horizontal(90), 9);
        const eighth = at(22.5); // phi = 135°
        expect(eighth[0]).toBeCloseTo(horizontal(22.5) * Math.cos(rad(135)), 9);
        expect(eighth[2]).toBeCloseTo(horizontal(22.5) * Math.sin(rad(135)), 9);
        // a revolution of the azimuth returns the direction but not the elevation (its period is 420 s)
        const turn = at(180);
        const start = at(0);
        expect(Math.atan2(turn[2], turn[0])).toBeCloseTo(Math.atan2(start[2], start[0]), 9);
        expect(turn[1]).not.toBeCloseTo(start[1], 3);
    });

    // @spec NC-ZOO-VIEW-020
    test("the distance is 5 * the eased spread clamped to [10 m, 30 m]", () => {
        expect(DISTANCE_MIN_M).toBe(10);
        expect(DISTANCE_MAX_M).toBe(30);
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
        expect(distance(5.2)).toBeCloseTo(26, 9); // 5 × 5.2 m = 26 m, under the 30 m ceiling
        expect(distance(6)).toBeCloseTo(30, 9);
        expect(distance(7)).toBeCloseTo(30, 9);
        expect(distance(40)).toBeCloseTo(30, 9);
        expect(orbitDistance(1)).toBe(10);
        expect(orbitDistance(4)).toBe(20);
        expect(orbitDistance(100)).toBe(30);
    });

    // @spec NC-ZOO-VIEW-020
    test("advance(dt) eases the centre (vector distance) and the spread toward their targets with the τ of their gaps, then places the eye from the moved values", () => {
        const r = rig();
        r.centreTarget = [10, 20, -6];
        r.spreadTarget = 3;
        r.spread = 2.5; // 5 * 2.5 = 12.5 m: above the floor, so the distance follows the spread
        const gap = Math.hypot(10 - 0, 20 - SUMMIT_CRUISE[1], -6 - 0);
        expect(gap).toBeGreaterThan(5); // far: the fast end of the ease
        const pose = r.advance(2.5, 0, flat);
        const kc = 1 - Math.exp(-2.5 / 1.5);
        const ks = 1 - Math.exp(-2.5 / (10 + (2 - 10) * (0.5 / 3)));
        expect(r.centre[0]).toBeCloseTo(10 * kc, 12);
        expect(r.centre[1]).toBeCloseTo(SUMMIT_CRUISE[1] + (20 - SUMMIT_CRUISE[1]) * kc, 12);
        expect(r.centre[2]).toBeCloseTo(-6 * kc, 12);
        expect(r.spread).toBeCloseTo(2.5 + (3 - 2.5) * ks, 12);
        expect(pose.centre).toEqual(r.centre);
        const d = Math.max(10, Math.min(30, 5 * r.spread));
        expect(pose.eye[2]).toBeCloseTo(r.centre[2] + d * Math.cos(rad(12)), 12);
        expect(pose.eye[1]).toBeCloseTo(r.centre[1] + d * Math.sin(rad(12)), 12);
        // the targets themselves are not eased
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

describe("the interest schedule (zoo-design.md §8.8)", () => {
    const stat = (n: number): FlockStats => ({ n, cx: n, cy: 2 * n, cz: 3 * n, r: 4 * n });
    /** Species 0..3 then all birds. */
    const counts = (species: number[], all = 1000) => [...species, all].map(stat);
    const plenty = counts([100, 200, 300, 400]);

    // @spec NC-ZOO-VIEW-021
    test("the flocks are named all birds, starlings, swifts, finches and gulls", () => {
        expect(FLOCK_NAMES).toEqual(["starlings", "swifts", "finches", "gulls", "all birds"]);
        expect(INTEREST_SEGMENT_S).toBe(75);
        expect(MIN_FLOCK).toBe(32);
    });

    // @spec NC-ZOO-VIEW-021
    test("presentation time in segments of 75 s cycles all birds, starlings, all, swifts, all, finches, all, gulls: a ten-minute round", () => {
        const round: [number, string][] = [
            [0, "all birds"], [74.9, "all birds"],
            [75, "starlings"], [149.9, "starlings"],
            [150, "all birds"], [224.9, "all birds"],
            [225, "swifts"], [299.9, "swifts"],
            [300, "all birds"],
            [375, "finches"], [449.9, "finches"],
            [450, "all birds"],
            [525, "gulls"], [599.9, "gulls"],
            [600, "all birds"], // the round starts over
            [675, "starlings"], [825, "swifts"], [1200, "all birds"], [1725, "gulls"], // segments 9, 11, 16 and 23 of later rounds
        ];
        for (const [time, name] of round) expect(followedFlock(time, plenty).name as string, `time ${time}`).toBe(name);
    });

    // @spec NC-ZOO-VIEW-021
    test("the followed flock indexes the five statistics: species 0..3, then all birds", () => {
        expect(followedFlock(0, plenty).index).toBe(4);
        expect(followedFlock(75, plenty).index).toBe(0);
        expect(followedFlock(225, plenty).index).toBe(1);
        expect(followedFlock(375, plenty).index).toBe(2);
        expect(followedFlock(525, plenty).index).toBe(3);
        expect(plenty[followedFlock(525, plenty).index]).toEqual(stat(400));
    });

    // @spec NC-ZOO-VIEW-021
    test("a species segment whose statistic counts fewer than 32 birds follows all birds instead; 32 are enough", () => {
        const sparse = counts([31, 32, 5, 0]);
        expect(followedFlock(75, sparse)).toEqual({ index: 4, name: "all birds" }); // 31 starlings
        expect(followedFlock(225, sparse)).toEqual({ index: 1, name: "swifts" }); // 32 swifts
        expect(followedFlock(375, sparse)).toEqual({ index: 4, name: "all birds" });
        expect(followedFlock(525, sparse)).toEqual({ index: 4, name: "all birds" }); // no gulls at all
    });

    // @spec NC-ZOO-VIEW-021
    test("the all-birds segments follow all birds however few there are, and the schedule reads the species counts, not the all-birds count", () => {
        const few = counts([4, 3, 2, 1], 10);
        for (const time of [0, 150, 300, 450, 600]) expect(followedFlock(time, few)).toEqual({ index: 4, name: "all birds" });
        const lone = counts([100, 0, 0, 0], 100);
        expect(followedFlock(75, lone).name).toBe("starlings");
        expect(followedFlock(225, lone).name).toBe("all birds");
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
        expect(r.centre).toEqual(SUMMIT_CRUISE); // observing never moves the eased values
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
