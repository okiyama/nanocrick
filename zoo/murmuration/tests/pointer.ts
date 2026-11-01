import { viewportToWorld } from "@dylanebert/shallot/rendering";
import { airPoint, type AirPoint } from "../src/plugin/airpoint";
import type { Exhibit } from "./exhibit";
import { readConsts } from "./helpers";

/** Pointer position (texture pixels) of the command tests: below the centre of the 640x360 view, so the ray still climbs at the start pose. */
export const POINTER = { x: 320, y: 220 };

/**
 * The pointer's air point (zoo-design.md §8.3) for the exhibit's camera, computed with the unit-tested
 * `airPoint` over the module's own `nz_ground_z` and `nz_consts_json` (micrometres).
 */
export function airOf(x: Exhibit): AirPoint {
    const ray = viewportToWorld(x.world, x.camera, POINTER.x, POINTER.y)!;
    const ex = x.module().exports;
    return airPoint({ origin: ray.origin, dir: ray.dir }, (px, py) => ex.nz_ground_z(px, py), readConsts(ex));
}
