import { expect, setDefaultTimeout, test } from "bun:test";
import { Camera, Transform } from "@dylanebert/shallot";
import { Listener } from "@dylanebert/shallot/audio";
import { pointerMove, pointerWheel, pressButton, releaseButton } from "@dylanebert/shallot/input";
import { viewportToWorld } from "@dylanebert/shallot/rendering";
import { TIMEOUT } from "@dylanebert/shallot/testing";
import { CameraView } from "../src/plugin/camera-system";
import { flockTargets } from "../src/plugin/camera";
import { CONSTS } from "../src/sim/consts";
import { type Exhibit, FRAME_H, FRAME_W, withExhibit } from "./exhibit";

setDefaultTimeout(TIMEOUT.node);

const rad = (deg: number) => (deg * Math.PI) / 180;
const UM = 1e-6;
const SUMMIT = [0, CONSTS.Z_CRUISE * UM, 0] as const;

const eyeOf = (x: Exhibit) => Array.from(x.world.get(x.camera, Transform)!.translation).slice(0, 3);
const rig = (x: Exhibit) => x.world.resource(CameraView).rig!;
/** The unit direction of the ray through the centre of the 640x360 texture. */
const forward = (x: Exhibit) => viewportToWorld(x.world, x.camera, FRAME_W / 2, FRAME_H / 2)!.dir;

// @spec NC-ZOO-VIEW-020, NC-ZOO-VIEW-021
test("the exhibit opens on the summit at Z_CRUISE with a 2 m spread: the eye 10 m out at azimuth 90° and elevation 12°, looking at the centre, vertical field of view 50°", async () => {
    await withExhibit((x) => {
        x.world.step(0);
        const eye = eyeOf(x);
        expect(eye[0]!).toBeCloseTo(0, 3);
        expect(eye[1]!).toBeCloseTo(SUMMIT[1] + 10 * Math.sin(rad(12)), 3);
        expect(eye[2]!).toBeCloseTo(10 * Math.cos(rad(12)), 3);
        const f = forward(x);
        const want = [0 - eye[0]!, SUMMIT[1] - eye[1]!, 0 - eye[2]!];
        const len = Math.hypot(...want);
        for (let i = 0; i < 3; i++) expect(f[i]!).toBeCloseTo(want[i]! / len, 3);
        expect(x.world.get(x.camera, Camera)!.fov).toBeCloseTo(50, 6);
        expect(rig(x).centreTarget).toEqual([...SUMMIT]);
        expect(rig(x).spreadTarget).toBe(2);
    });
});

// @spec NC-ZOO-VIEW-020
test("the audio listener is on the camera entity, so it sits at the eye", async () => {
    await withExhibit((x) => {
        x.world.step(0);
        expect(x.world.has(x.camera, Listener)).toBe(true);
    });
});

// @spec NC-ZOO-VIEW-020, NC-ZOO-VIEW-021
test("the camera system runs after the upload system: the frame that completes a sim tick already lags toward that tick's targets", async () => {
    await withExhibit((x) => {
        x.world.step(0);
        x.ticks(3);
        x.world.step(2.5);
        const k = 1 - Math.exp(-x.world.time.deltaTime / 2.5);
        const target = rig(x).centreTarget;
        const expected = SUMMIT.map((v, i) => v + (target[i]! - v) * k);
        expect(Math.hypot(...target.map((v, i) => v - SUMMIT[i]!))).toBeGreaterThan(0.05); // the flock is not at the opening point
        for (let i = 0; i < 3; i++) expect(rig(x).centre[i]!).toBeCloseTo(expected[i]!, 6);
    });
});

// @spec NC-ZOO-VIEW-020
test("pointer drags and the wheel do not move or turn the camera or change its field of view", async () => {
    await withExhibit((x) => {
        x.world.step(0);
        const eye = eyeOf(x);
        const f = Array.from(forward(x));
        pointerMove(x.world, 320, 180);
        pressButton(x.world, "left");
        x.world.step(0);
        pointerMove(x.world, 520, 60);
        pointerWheel(x.world, 300);
        x.world.step(0);
        releaseButton(x.world, "left");
        x.world.step(0);
        expect(eyeOf(x)).toEqual(eye);
        const after = Array.from(forward(x));
        for (let i = 0; i < 3; i++) expect(after[i]!).toBeCloseTo(f[i]!, 6);
        expect(x.world.get(x.camera, Camera)!.fov).toBeCloseTo(50, 6);
    });
});

// @spec NC-ZOO-VIEW-020
test("the camera orbits its smoothed centre: azimuth 90° + 360° * time / 180 s, elevation 12°, distance 5 * the smoothed spread within [10 m, 26 m], never below the ground plus 1.5 m", async () => {
    await withExhibit((x) => {
        const m = x.module();
        for (const dt of [1 / 60, 0.25, 3, 12.5, 40, 5, 0.5]) {
            x.ticks(3);
            x.world.step(dt);
            const t = x.world.time.elapsed;
            const c = rig(x).centre;
            const eye = eyeOf(x);
            const d = Math.max(10, Math.min(26, 5 * rig(x).spread));
            const phi = rad(90) + (2 * Math.PI * t) / 180;
            const lim = 64 * CONSTS.W;
            const ground = m.groundZ(Math.max(-lim, Math.min(lim, Math.trunc(eye[0]! * 1e6))), Math.max(-lim, Math.min(lim, Math.trunc(-eye[2]! * 1e6)))) * UM;
            const wantY = Math.max(c[1] + d * Math.sin(rad(12)), ground + 1.5);
            expect(eye[0]! - c[0]).toBeCloseTo(d * Math.cos(rad(12)) * Math.cos(phi), 3);
            expect(eye[2]! - c[2]).toBeCloseTo(d * Math.cos(rad(12)) * Math.sin(phi), 3);
            expect(eye[1]!).toBeCloseTo(wantY, 3);
            expect(eye[1]!).toBeGreaterThanOrEqual(ground + 1.5 - 1e-3);
        }
    });
});

// @spec NC-ZOO-VIEW-021
test("after a frame with a completed sim tick the targets are the flock's centroid in render metres (x, z, -y) and its rms radius in metres; the smoothed values only move by the lag", async () => {
    await withExhibit((x) => {
        const m = x.module();
        x.world.step(0);
        expect(rig(x).centre).toEqual([...SUMMIT]);

        x.ticks(3);
        x.world.step(0);
        const s = m.flockStats();
        expect(s.n).toBeGreaterThan(0);
        const want = flockTargets(s)!;
        expect(rig(x).centreTarget).toEqual(want.centre);
        expect(rig(x).spreadTarget).toBe(want.spread);
        expect(rig(x).centreTarget[0]).toBeCloseTo(s.cx * UM, 9);
        expect(rig(x).centreTarget[1]).toBeCloseTo(s.cz * UM, 9);
        expect(rig(x).centreTarget[2]).toBeCloseTo(-s.cy * UM, 9);
        expect(rig(x).spreadTarget).toBeCloseTo(s.r * UM, 9);
        expect(rig(x).centre).toEqual([...SUMMIT]); // dt = 0: the targets moved, the smoothed centre did not

        // a frame without a completed sim tick leaves the targets alone (the next sim tick is two fixed ticks away)
        const before = [...rig(x).centreTarget];
        x.ticks(2);
        x.world.step(0);
        expect(rig(x).centreTarget).toEqual(before as [number, number, number]);
        expect(rig(x).centre).toEqual([...SUMMIT]);
    });
});

// @spec NC-ZOO-VIEW-021
test("when no boid is alive the targets keep their last values", async () => {
    await withExhibit((x) => {
        const m = x.module();
        x.ticks(3);
        x.world.step(0);
        const words = new Uint32Array(m.table().slice().buffer);
        const boids: number[] = [];
        for (let s = 0; s < m.slotCount; s++) if ((words[s * 16 + 7]! & 1) === 1 && (words[s * 16 + 6]! & 0xffff) === 0) boids.push(s);
        let last: { centre: [number, number, number]; spread: number } | undefined;
        for (let from = 0; from < boids.length; from += 256) {
            for (const s of boids.slice(from, from + 256)) {
                m.encodeCommand(4, s, s, 1, m.currentTick(), 0, 0, 0, 0, 0, 0, 0, 0, 0);
                m.ingest();
            }
            last = { centre: [...rig(x).centreTarget], spread: rig(x).spreadTarget };
            x.ticks(3);
            x.world.step(0);
        }
        expect(m.alive(0)).toBe(0);
        expect(m.flockStats().n).toBe(0);
        expect(rig(x).centreTarget).toEqual(last!.centre);
        expect(rig(x).spreadTarget).toBe(last!.spread);
    });
});
