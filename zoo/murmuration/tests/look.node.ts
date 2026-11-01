import { expect, setDefaultTimeout, test } from "bun:test";
import { Camera, Transform } from "@dylanebert/shallot";
import { pointerMove, pointerWheel, pressButton, releaseButton } from "@dylanebert/shallot/input";
import { viewportToWorld } from "@dylanebert/shallot/rendering";
import { TIMEOUT } from "@dylanebert/shallot/testing";
import { type Exhibit, FRAME_H, FRAME_W, withExhibit } from "./exhibit";

setDefaultTimeout(TIMEOUT.node);

const rad = (deg: number) => (deg * Math.PI) / 180;
const EYE = [0, 4.194304 + 1.2, 0]; // (0, H_HILL + 1.2 m, 0) in render coordinates

/** The view direction and eye of the exhibit's camera: the ray through the centre of its 640x360 texture. */
const view = (x: Exhibit) => viewportToWorld(x.world, x.camera, FRAME_W / 2, FRAME_H / 2)!;

function drag(x: Exhibit, dx: number, dy: number) {
    pointerMove(x.world, 320, 180);
    pressButton(x.world, "left");
    x.world.step(0);
    pointerMove(x.world, 320 + dx, 180 + dy);
    x.world.step(0);
    releaseButton(x.world, "left");
    x.world.step(0);
}

// @spec NC-ZOO-VIEW-020
test("the camera starts at the summit 1.2 m above the hill, looking toward world +y (render -z), up 30°, with a 60° vertical field of view", async () => {
    await withExhibit((x) => {
        x.world.step(0);
        const ray = view(x);
        const t = Array.from(x.world.get(x.camera, Transform)!.translation);
        for (let i = 0; i < 3; i++) expect(t[i]!).toBeCloseTo(EYE[i]!, 3);
        expect(ray.dir[0]).toBeCloseTo(0, 3);
        expect(ray.dir[1]).toBeCloseTo(Math.sin(rad(30)), 3);
        expect(ray.dir[2]).toBeCloseTo(-Math.cos(rad(30)), 3);
        expect(x.world.get(x.camera, Camera)!.fov).toBeCloseTo(60, 6);
    });
});

// @spec NC-ZOO-VIEW-020
test("a pointer drag turns the view and never moves the camera; the pitch stays within [-35°, 85°] however far the drag goes", async () => {
    await withExhibit((x) => {
        x.world.step(0);
        const start = view(x).dir;
        drag(x, 120, 0);
        const turned = view(x).dir;
        expect(Math.hypot(turned[0] - start[0], turned[2] - start[2])).toBeGreaterThan(0.05);
        expect(turned[1]).toBeCloseTo(start[1], 2); // a sideways drag keeps the pitch

        const reached: number[] = [];
        for (const dy of [250, -250]) {
            for (let i = 0; i < 60; i++) drag(x, 0, dy);
            reached.push(Math.round(Math.asin(view(x).dir[1]) * (180 / Math.PI)));
        }
        expect(reached.sort((a, b) => a - b)).toEqual([-35, 85]);

        const t = Array.from(x.world.get(x.camera, Transform)!.translation);
        for (let i = 0; i < 3; i++) expect(t[i]!).toBeCloseTo(EYE[i]!, 3);
    });
});

// @spec NC-ZOO-VIEW-020
test("the wheel zooms the vertical field of view within [35°, 90°] and both limits are reached", async () => {
    await withExhibit((x) => {
        x.world.step(0);
        const fov = () => x.world.get(x.camera, Camera)!.fov;
        pointerWheel(x.world, 100);
        x.world.step(0);
        expect(fov()).not.toBeCloseTo(60, 3);
        const reached: number[] = [];
        for (const delta of [500, -500]) {
            for (let i = 0; i < 80; i++) {
                pointerWheel(x.world, delta);
                x.world.step(0);
            }
            reached.push(Math.round(fov() * 1e6) / 1e6);
        }
        expect(reached.sort((a, b) => a - b)).toEqual([35, 90]);
        const t = Array.from(x.world.get(x.camera, Transform)!.translation);
        for (let i = 0; i < 3; i++) expect(t[i]!).toBeCloseTo(EYE[i]!, 3);
    });
});
