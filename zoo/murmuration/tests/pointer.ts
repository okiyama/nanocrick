import { viewportToWorld } from "@dylanebert/shallot/rendering";
import type { Exhibit } from "./exhibit";
import { W } from "./records";

export const POINTER = { x: 320, y: 220 }; // below the horizon of the exhibit camera, in texture pixels
const clamp = (v: number) => Math.max(-W, Math.min(W, v));

/** The pointer's ground position in micrometers: the viewportToWorld ray meets y = 0, clamped to [-W, W]. */
export function ground(x: Exhibit): { x: number; y: number } {
    const ray = viewportToWorld(x.world, x.camera, POINTER.x, POINTER.y)!;
    const t = -ray.origin[1] / ray.dir[1];
    return {
        x: clamp(Math.round((ray.origin[0] + t * ray.dir[0]) * 1e6)),
        y: clamp(Math.round((ray.origin[2] + t * ray.dir[2]) * 1e6)),
    };
}
