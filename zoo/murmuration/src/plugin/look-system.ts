import { Camera, type Resource, type System, Transform, lookAtRotation } from "@dylanebert/shallot";
import { Devices } from "@dylanebert/shallot/input";
import { ZooHost } from "./host";
import { LookState } from "./look";

export interface LookViewValue {
    look: LookState | undefined;
    /** Pointer position at the previous frame of a held drag, or `undefined` while no drag is held. */
    anchor: { x: number; y: number } | undefined;
}

/** The viewer's look state (zoo-design.md §8.8), created with the scene. */
export const LookView: Resource<LookViewValue> = {
    create: () => ({ look: undefined, anchor: undefined }),
};

/** Aim the camera entity along the look state and set its field of view; the eye never moves. */
export function applyLook(world: import("@dylanebert/shallot").World, camera: number, look: LookState): void {
    const [ex, ey, ez] = look.position;
    const [fx, fy, fz] = look.forward();
    const [x, y, z, w] = lookAtRotation(ex, ey, ez, ex + fx, ey + fy, ez + fz);
    world.storage(Transform).rotation.set(camera, x, y, z, w);
    world.storage(Camera).fov.set(camera, look.fov);
}

/**
 * `Murmuration/Look` (simulation group): the pointer drag (the left button held; the movement is the change of the
 * pointer position between frames) turns the view, the wheel zooms the field of view.
 * @spec NC-ZOO-VIEW-020
 */
export const LookSystem: System = {
    name: "Murmuration/Look",
    group: "simulation",
    update(world) {
        const view = world.resource(LookView);
        const camera = world.resource(ZooHost).camera;
        if (!view.look || camera < 0) return;
        const pointer = world.resource(Devices).pointer;
        let changed = false;
        if (pointer.left) {
            if (view.anchor) {
                const dx = pointer.x - view.anchor.x;
                const dy = pointer.y - view.anchor.y;
                if (dx !== 0 || dy !== 0) {
                    view.look.drag(dx, dy);
                    changed = true;
                }
            }
            view.anchor = { x: pointer.x, y: pointer.y };
        } else {
            view.anchor = undefined;
        }
        if (pointer.scroll !== 0) {
            view.look.zoom(pointer.scroll);
            changed = true;
        }
        if (changed) applyLook(world, camera, view.look);
    },
};
