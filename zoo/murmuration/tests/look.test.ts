import { describe, expect, test } from "bun:test";
import { LookState } from "../src/plugin/look";

const H_HILL_UM = 4_194_304; // zoo-design.md §3.1 (the page reads it from nz_consts_json)
const rad = (deg: number) => (deg * Math.PI) / 180;

describe("LookState (zoo-design.md §8.8)", () => {
    // @spec NC-ZOO-VIEW-020
    test("starts at the summit 1.2 m above the hill, looking toward world +y (render -z), up 30°, field of view 60°", () => {
        const look = new LookState(H_HILL_UM);
        expect(look.position[0]).toBeCloseTo(0, 9);
        expect(look.position[1]).toBeCloseTo(4.194304 + 1.2, 6);
        expect(look.position[2]).toBeCloseTo(0, 9);
        expect(look.pitch).toBeCloseTo(30, 9);
        expect(look.fov).toBeCloseTo(60, 9);
        const f = look.forward();
        expect(f[0]).toBeCloseTo(0, 9);
        expect(f[1]).toBeCloseTo(Math.sin(rad(30)), 9);
        expect(f[2]).toBeCloseTo(-Math.cos(rad(30)), 9);
        expect(Math.hypot(...f)).toBeCloseTo(1, 9);
    });

    // @spec NC-ZOO-VIEW-020
    test("drag turns the view; yaw is unbounded and accumulates linearly; dragging sideways leaves the pitch alone", () => {
        const look = new LookState(H_HILL_UM);
        const yaw0 = look.yaw;
        look.drag(10, 0);
        const step = look.yaw - yaw0;
        expect(Math.abs(step)).toBeGreaterThan(0);
        expect(look.pitch).toBeCloseTo(30, 9);
        look.drag(10, 0);
        expect(look.yaw - yaw0).toBeCloseTo(2 * step, 9);
        look.drag(-20, 0);
        expect(look.yaw).toBeCloseTo(yaw0, 9);
        look.drag(100_000, 0);
        expect(Math.abs(look.yaw - yaw0)).toBeGreaterThan(720); // not wrapped or clamped
        const f = look.forward();
        expect(f[1]).toBeCloseTo(Math.sin(rad(30)), 9); // the pitch is untouched by turning
    });

    // @spec NC-ZOO-VIEW-020
    test("the pitch is clamped to [-35°, 85°] and both limits are reached", () => {
        const reached = new Set<number>();
        for (const dy of [1e6, -1e6]) {
            const look = new LookState(H_HILL_UM);
            look.drag(0, dy);
            reached.add(Math.round(look.pitch * 1e9) / 1e9);
            look.drag(0, dy); // dragging on past the limit changes nothing
            expect(reached.has(Math.round(look.pitch * 1e9) / 1e9)).toBe(true);
            expect(look.forward()[1]).toBeCloseTo(Math.sin(rad(look.pitch)), 9);
        }
        expect(reached).toEqual(new Set([-35, 85]));
        const look = new LookState(H_HILL_UM);
        look.drag(0, 4);
        const moved = look.pitch - 30;
        expect(moved).not.toBe(0);
        look.drag(0, -4);
        expect(look.pitch).toBeCloseTo(30, 9);
    });

    // @spec NC-ZOO-VIEW-020
    test("the wheel zooms the vertical field of view within [35°, 90°] and both limits are reached", () => {
        const reached = new Set<number>();
        for (const delta of [1e6, -1e6]) {
            const look = new LookState(H_HILL_UM);
            look.zoom(delta);
            look.zoom(delta);
            reached.add(look.fov);
        }
        expect(reached).toEqual(new Set([35, 90]));
        const look = new LookState(H_HILL_UM);
        look.zoom(1);
        const changed = look.fov - 60;
        expect(changed).not.toBe(0);
        look.zoom(-1);
        expect(look.fov).toBeCloseTo(60, 9);
        look.zoom(1);
        look.zoom(1);
        expect(look.fov - 60).toBeCloseTo(2 * changed, 9);
    });

    // @spec NC-ZOO-VIEW-020
    test("the position never moves, whatever the viewer does", () => {
        const look = new LookState(H_HILL_UM);
        const start = [...look.position];
        for (let i = 0; i < 50; i++) {
            look.drag((i % 7) * 13 - 40, (i % 5) * 9 - 18);
            look.zoom((i % 3) - 1);
        }
        look.drag(1e6, -1e6);
        look.zoom(1e6);
        expect([...look.position]).toEqual(start);
    });
});
