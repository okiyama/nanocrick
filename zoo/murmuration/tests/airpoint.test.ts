import { describe, expect, test } from "bun:test";
import { airPoint, type AirConsts, type AirRay } from "../src/plugin/airpoint";

// zoo-design.md §3.1 / §3.4 values, in micrometres (the page reads them from nz_consts_json at run time).
const C: AirConsts = { W: 16_777_216, Z_MAX: 16_777_216, Z_AIR: 8_388_608 };
const H_HILL = 4_194_304;
const R2 = 8_388_608 ** 2;
const M = 1_000_000;

/** `ground(x, y)` of zoo-design.md §3.5, the test double of `nz_ground_z`. */
const ground = (x: number, y: number) => {
    const q = Math.floor((x * x + y * y) / 65536);
    return q >= R2 / 65536 ? 0 : H_HILL - Math.trunc((H_HILL * q) / 2 ** 30);
};

const EYE: [number, number, number] = [0, 5.394304, 0]; // an eye below the plane z = Z_AIR (8.388608 m)
const HIGH: [number, number, number] = [0, 13.6, 9.8]; // an orbit eye above the plane
const ray = (dir: [number, number, number], origin: [number, number, number] = EYE): AirRay => {
    const n = Math.hypot(...dir);
    return { origin, dir: [dir[0] / n, dir[1] / n, dir[2] / n] };
};
/** A ray climbing by `deg` toward world +y (render -z). */
const climb = (deg: number, origin = EYE) => {
    const a = (deg * Math.PI) / 180;
    return ray([0, Math.sin(a), -Math.cos(a)], origin);
};
const near = (a: number, b: number, tol = 2) => Math.abs(a - b) <= tol;

describe("airPoint (zoo-design.md §8.3)", () => {
    // @spec NC-ZOO-VIEW-008
    test("a climbing ray meets the plane z = Z_AIR: the point lies at altitude Z_AIR, world +y is render -z", () => {
        const g = airPoint(climb(30), ground, C);
        const s = (C.Z_AIR * 1e-6 - EYE[1]) / Math.sin(Math.PI / 6); // distance along the ray to the plane
        expect(near(g.z, C.Z_AIR)).toBe(true);
        expect(near(g.x, 0)).toBe(true);
        expect(near(g.y, Math.trunc(s * Math.cos(Math.PI / 6) * M))).toBe(true);
        for (const v of [g.x, g.y, g.z]) expect(Number.isInteger(v)).toBe(true);
    });

    // @spec NC-ZOO-VIEW-008
    test("a steep climbing ray lands near the eye; render x is world x and render y is the altitude", () => {
        const dir = ray([0.3, 0.9, -0.2]).dir;
        const g = airPoint({ origin: EYE, dir }, ground, C);
        const s = (C.Z_AIR * 1e-6 - EYE[1]) / dir[1];
        expect(near(g.z, C.Z_AIR)).toBe(true);
        expect(near(g.x, Math.trunc(s * dir[0] * M))).toBe(true);
        expect(near(g.y, Math.trunc(s * -dir[2] * M))).toBe(true);
    });

    // @spec NC-ZOO-VIEW-008
    test("a descending ray from an eye above the plane meets it ahead: the point lies at altitude Z_AIR at the signed distance along the ray", () => {
        const a = (20 * Math.PI) / 180;
        const g = airPoint(ray([0, -Math.sin(a), -Math.cos(a)], HIGH), ground, C);
        const s = (HIGH[1] - C.Z_AIR * 1e-6) / Math.sin(a); // 15.2 m to the plane
        expect(s).toBeLessThan(30);
        expect(near(g.z, C.Z_AIR)).toBe(true);
        expect(near(g.y, Math.trunc(-(HIGH[2] - s * Math.cos(a)) * M))).toBe(true);
    });

    // @spec NC-ZOO-VIEW-008
    test("a descending ray whose plane is farther than 30 m is capped at 30 m; a climbing ray from above the plane (the plane is behind) also gives 30 m", () => {
        const a = (5 * Math.PI) / 180;
        const down = airPoint(ray([0, -Math.sin(a), -Math.cos(a)], HIGH), ground, C); // plane 52 m ahead
        expect(down.z).toBe(Math.trunc((HIGH[1] - 30 * Math.sin(a)) * M));
        const up = airPoint(ray([0, Math.sin(a), -Math.cos(a)], HIGH), ground, C); // plane behind the eye
        expect(up.z).toBe(Math.min(C.Z_MAX - M, Math.trunc((HIGH[1] + 30 * Math.sin(a)) * M)));
        expect(up.y).toBe(C.W - M);
    });

    // @spec NC-ZOO-VIEW-008
    test("a ray parallel to the plane gives 30 m", () => {
        const g = airPoint(ray([1, 0, 0], HIGH), ground, C);
        expect(g.x).toBe(C.W - M); // 30 m along +x is beyond the wall
        expect(g.z).toBe(Math.trunc(HIGH[1] * M));
    });

    // @spec NC-ZOO-VIEW-008
    test("positions are converted to micrometres by truncation toward zero", () => {
        const g = airPoint({ origin: [0.0000019, 5, 0.0000019], dir: [0, 1, 0] }, ground, C);
        // a vertical climb from below the plane: the point is on the axis; 1.9 um truncates to 1, and -1.9 um to -1
        expect(g.x).toBe(1);
        expect(g.y).toBe(-1);
    });

    // @spec NC-ZOO-VIEW-008
    test("a climbing ray whose plane is farther than 30 m is capped at 30 m: the altitude is the capped point's, not Z_AIR; x and y are clamped", () => {
        const origin: [number, number, number] = [0, 2, 0];
        const g = airPoint(climb(10, origin), ground, C);
        expect(near(g.z, Math.trunc((2 + 30 * Math.sin((10 * Math.PI) / 180)) * M))).toBe(true);
        expect(g.z).not.toBe(C.Z_AIR);
        expect(g.y).toBe(C.W - M); // 30 m * cos 10° = 29.5 m is beyond the horizontal clamp
        expect(g.x).toBe(0);
    });

    // @spec NC-ZOO-VIEW-008
    test("a level ray gives the point 30 m ahead, and a nearly level climbing ray gives the same cap", () => {
        const level = airPoint(ray([0, 0, -1]), ground, C);
        expect(level).toEqual({ x: 0, y: C.W - M, z: Math.trunc(EYE[1] * M) });
        const almost = airPoint(ray([0, 1e-9, -1]), ground, C);
        expect(almost.y).toBe(C.W - M);
        expect(near(almost.z, level.z)).toBe(true);
    });

    // @spec NC-ZOO-VIEW-008
    test("a descending ray gives the point 30 m along it, raised to 1 m above the ground at the clamped x and y", () => {
        const a = (80 * Math.PI) / 180;
        const g = airPoint(ray([0, -Math.sin(a), -Math.cos(a)]), ground, C);
        expect(near(g.y, Math.trunc(30 * Math.cos(a) * M))).toBe(true); // 5.2 m: inside the horizontal clamp
        expect(g.z).toBe(ground(g.x, g.y) + M);
        expect(g.z).toBeGreaterThan(M); // on the hill
        const shallow = airPoint(ray([0, -0.2, -1]), ground, C); // 30 m along it is 0.5 m below the plane z = 0, beyond the walls horizontally
        expect(shallow.y).toBe(C.W - M);
        expect(shallow.z).toBe(ground(shallow.x, shallow.y) + M); // beyond R_HILL the ground is 0: the floor is 1 m
        expect(shallow.z).toBe(M);
    });

    // @spec NC-ZOO-VIEW-008
    test("the horizontal clamp is [-W + 1 m, W - 1 m] on both axes", () => {
        expect(airPoint(ray([-1, 0, 0]), ground, C).x).toBe(-(C.W - M));
        expect(airPoint(ray([1, 0, 0]), ground, C).x).toBe(C.W - M);
        expect(airPoint(ray([0, 0, 1]), ground, C).y).toBe(-(C.W - M));
        expect(airPoint(ray([0, 0, -1]), ground, C).y).toBe(C.W - M);
    });

    // @spec NC-ZOO-VIEW-008
    test("the vertical clamp is [ground(x, y) + 1 m, Z_MAX - 1 m]", () => {
        const high = airPoint(ray([0, 0, -1], [0, 17.5, 0]), ground, C);
        expect(high.z).toBe(C.Z_MAX - M);
        const low = airPoint(ray([0, 0, -1], [0, 0.2, 0]), ground, C);
        expect(low.z).toBe(M);
    });

    // @spec NC-ZOO-VIEW-008
    test("for any ray from the viewer, the point is integral and inside the clamps", () => {
        let seed = 7;
        const rnd = () => ((seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 2 ** 32) * 2 - 1;
        for (let i = 0; i < 300; i++) {
            const dir = [rnd(), rnd(), rnd() - 0.2] as [number, number, number];
            if (Math.hypot(...dir) < 0.1) continue;
            const g = airPoint(ray(dir), ground, C);
            for (const v of [g.x, g.y, g.z]) expect(Number.isInteger(v)).toBe(true);
            expect(Math.abs(g.x)).toBeLessThanOrEqual(C.W - M);
            expect(Math.abs(g.y)).toBeLessThanOrEqual(C.W - M);
            expect(g.z).toBeGreaterThanOrEqual(ground(g.x, g.y) + M);
            expect(g.z).toBeLessThanOrEqual(C.Z_MAX - M);
        }
    });
});
