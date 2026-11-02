import { Camera, type System, Transform, lookAtRotation, type World } from "@dylanebert/shallot";
import { CONSTS } from "../sim/consts";
import type { PureModule } from "../sim/module";
import { CameraRig, CameraView, type CameraPose, eyeGround } from "./camera";

export { CameraView };
import { ZooHost } from "./host";
import { presentationTime, UploadSystem } from "./upload";

const UM = 1e-6;

/** A new rig on the summit at `Z_CRUISE` with a spread of `2 m`: the targets before the first flock reading. */
export function openingRig(): CameraRig {
    return new CameraRig([0, CONSTS.Z_CRUISE * UM, 0], 2);
}

/** The module's ground height in metres below the eye (the lift of zoo-design.md §8.8). */
export function groundAtRender(module: Pick<PureModule, "groundZ">): (x: number, z: number) => number {
    return eyeGround((x, y) => module.groundZ(x, y), 64 * CONSTS.W);
}

/** Put the camera entity at the pose: translation, rotation toward the centre, vertical field of view. */
export function placeCamera(world: World, camera: number, pose: CameraPose): void {
    const [ex, ey, ez] = pose.eye;
    const [cx, cy, cz] = pose.centre;
    world.storage(Transform).translation.set(camera, ex, ey, ez, 0);
    const [x, y, z, w] = lookAtRotation(ex, ey, ez, cx, cy, cz, pose.up[0], pose.up[1], pose.up[2]);
    world.storage(Transform).rotation.set(camera, x, y, z, w);
    world.storage(Camera).fov.set(camera, pose.fov);
}

/**
 * `Murmuration/Camera` (simulation group, after the upload system that feeds the targets): ease the centre and spread by the
 * frame's elapsed time, then place the camera on its orbit at the frame's presentation time (zoo-design.md §8.8). The pointer
 * and the wheel play no part.
 * @spec NC-ZOO-VIEW-020
 */
export const CameraSystem: System = {
    name: "Murmuration/Camera",
    group: "simulation",
    after: [UploadSystem],
    update(world) {
        const rig = world.resource(CameraView).rig;
        const host = world.resource(ZooHost);
        const module = host.pageModule;
        if (!rig || host.camera < 0 || !module) return;
        const time = world.time;
        placeCamera(world, host.camera, rig.advance(time.deltaTime, presentationTime(world), groundAtRender(module)));
    },
};
